//! 存储管理器
//!
//! 实现ScyllaDB和ClickHouse的统一存储管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tracing::info;

use super::clickhouse::{
    ClickHouseConfig, ClickHouseStorage, MarketDataRecord, OrderBookSnapshotRecord,
    TradeAnalysisRecord, UserBehaviorRecord,
};
use super::scylladb::{AccountBalance, OrderData, ScyllaDbConfig, ScyllaDbStorage, TradeData};
use pricelevel::OrderId;

/// 存储类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StorageType {
    /// 实时操作存储
    Realtime,
    /// 分析存储
    Analytics,
    /// 混合存储
    Hybrid,
}

/// 存储策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageStrategy {
    /// 存储类型
    pub storage_type: StorageType,
    /// 是否启用ScyllaDB
    pub enable_scylladb: bool,
    /// 是否启用ClickHouse
    pub enable_clickhouse: bool,
    /// 数据同步策略
    pub sync_strategy: SyncStrategy,
    /// 同步延迟（毫秒）
    pub sync_delay_ms: u64,
    /// 批量同步大小
    pub batch_sync_size: usize,
}

/// 同步策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SyncStrategy {
    /// 实时同步
    Realtime,
    /// 批量同步
    Batch,
    /// 定时同步
    Scheduled,
    /// 异步同步
    Async,
}

/// 存储管理器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageManagerConfig {
    /// ScyllaDB配置
    pub scylladb_config: ScyllaDbConfig,
    /// ClickHouse配置
    pub clickhouse_config: ClickHouseConfig,
    /// 存储策略
    pub storage_strategy: StorageStrategy,
    /// 是否启用缓存
    pub enable_cache: bool,
    /// 缓存大小
    pub cache_size: usize,
    /// 是否启用健康检查
    pub enable_health_check: bool,
    /// 健康检查间隔（秒）
    pub health_check_interval: u64,
}

impl Default for StorageManagerConfig {
    fn default() -> Self {
        Self {
            scylladb_config: ScyllaDbConfig::default(),
            clickhouse_config: ClickHouseConfig::default(),
            storage_strategy: StorageStrategy {
                storage_type: StorageType::Hybrid,
                enable_scylladb: true,
                enable_clickhouse: true,
                sync_strategy: SyncStrategy::Async,
                sync_delay_ms: 100,
                batch_sync_size: 1000,
            },
            enable_cache: true,
            cache_size: 10000,
            enable_health_check: true,
            health_check_interval: 30,
        }
    }
}

/// 存储管理器统计信息
#[derive(Debug, Clone, Default)]
pub struct StorageManagerStats {
    pub total_operations: u64,
    pub successful_operations: u64,
    pub failed_operations: u64,
    pub scylladb_operations: u64,
    pub clickhouse_operations: u64,
    pub sync_operations: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub avg_operation_time_ns: u64,
    pub min_operation_time_ns: u64,
    pub max_operation_time_ns: u64,
}

/// 统一存储管理器
pub struct StorageManager {
    scylladb: Option<Arc<Mutex<ScyllaDbStorage>>>,
    clickhouse: Option<Arc<Mutex<ClickHouseStorage>>>,
    config: StorageManagerConfig,
    stats: Arc<Mutex<StorageManagerStats>>,
    cache: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    is_running: Arc<std::sync::atomic::AtomicBool>,
}

impl StorageManager {
    /// 创建新的存储管理器
    pub fn new(config: StorageManagerConfig) -> Self {
        Self {
            scylladb: None,
            clickhouse: None,
            config,
            stats: Arc::new(Mutex::new(StorageManagerStats::default())),
            cache: Arc::new(Mutex::new(HashMap::new())),
            is_running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// 初始化存储管理器
    pub async fn initialize(&mut self) -> Result<(), String> {
        info!("初始化存储管理器...");

        // 初始化ScyllaDB
        if self.config.storage_strategy.enable_scylladb {
            let mut scylladb = ScyllaDbStorage::new(self.config.scylladb_config.clone());
            scylladb.connect().await?;
            self.scylladb = Some(Arc::new(Mutex::new(scylladb)));
            info!("ScyllaDB初始化成功");
        }

        // 初始化ClickHouse
        if self.config.storage_strategy.enable_clickhouse {
            let mut clickhouse = ClickHouseStorage::new(self.config.clickhouse_config.clone());
            clickhouse.connect().await?;
            self.clickhouse = Some(Arc::new(Mutex::new(clickhouse)));
            info!("ClickHouse初始化成功");
        }

        self.is_running
            .store(true, std::sync::atomic::Ordering::Relaxed);
        info!("存储管理器初始化完成");
        Ok(())
    }

    /// 存储订单
    pub async fn store_order(&self, order: OrderData) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ScyllaDB
        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.store_order(order.clone()).await?;
            self.update_stats(start_time, true, true, false);
        }

        // 同步到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let market_data = self.convert_order_to_market_data(&order);
            let mut storage = clickhouse.lock().unwrap();
            storage.batch_insert_market_data(vec![market_data]).await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 存储交易
    pub async fn store_trade(&self, trade: TradeData) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ScyllaDB
        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.store_trade(trade.clone()).await?;
            self.update_stats(start_time, true, true, false);
        }

        // 同步到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let trade_analysis = self.convert_trade_to_analysis(&trade);
            let mut storage = clickhouse.lock().unwrap();
            storage
                .batch_insert_trade_analysis(vec![trade_analysis])
                .await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 存储订单簿快照
    pub async fn store_order_book_snapshot(
        &self,
        snapshot: OrderBookSnapshotRecord,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            storage
                .batch_insert_order_book_snapshots(vec![snapshot])
                .await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 存储用户行为
    pub async fn store_user_behavior(&self, behavior: UserBehaviorRecord) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            storage.batch_insert_user_behavior(vec![behavior]).await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 批量存储订单
    pub async fn batch_store_orders(&self, orders: Vec<OrderData>) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ScyllaDB
        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.batch_store_orders(orders.clone()).await?;
            self.update_stats(start_time, true, true, false);
        }

        // 同步到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let market_data_records: Vec<MarketDataRecord> = orders
                .iter()
                .map(|order| self.convert_order_to_market_data(order))
                .collect();

            let mut storage = clickhouse.lock().unwrap();
            storage
                .batch_insert_market_data(market_data_records)
                .await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 批量存储交易
    pub async fn batch_store_trades(&self, trades: Vec<TradeData>) -> Result<(), String> {
        let start_time = Instant::now();

        // 存储到ScyllaDB
        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.batch_store_trades(trades.clone()).await?;
            self.update_stats(start_time, true, true, false);
        }

        // 同步到ClickHouse
        if let Some(clickhouse) = &self.clickhouse {
            let trade_analysis_records: Vec<TradeAnalysisRecord> = trades
                .iter()
                .map(|trade| self.convert_trade_to_analysis(trade))
                .collect();

            let mut storage = clickhouse.lock().unwrap();
            storage
                .batch_insert_trade_analysis(trade_analysis_records)
                .await?;
            self.update_stats(start_time, true, false, true);
        }

        Ok(())
    }

    /// 获取订单
    pub async fn get_order(&self, order_id: OrderId) -> Result<Option<OrderData>, String> {
        let start_time = Instant::now();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            let result = storage.get_order(order_id).await?;
            self.update_stats(start_time, true, true, false);
            return Ok(result);
        }

        self.update_stats(start_time, false, false, false);
        Err("ScyllaDB not available".to_string())
    }

    /// 获取用户订单
    pub async fn get_user_orders(
        &self,
        user_id: &str,
        limit: usize,
    ) -> Result<Vec<OrderData>, String> {
        let start_time = Instant::now();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            let result = storage.get_user_orders(user_id, limit).await?;
            self.update_stats(start_time, true, true, false);
            return Ok(result);
        }

        self.update_stats(start_time, false, false, false);
        Err("ScyllaDB not available".to_string())
    }

    /// 获取用户交易历史
    pub async fn get_user_trades(
        &self,
        user_id: &str,
        limit: usize,
    ) -> Result<Vec<TradeData>, String> {
        let start_time = Instant::now();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            let result = storage.get_user_trades(user_id, limit).await?;
            self.update_stats(start_time, true, true, false);
            return Ok(result);
        }

        self.update_stats(start_time, false, false, false);
        Err("ScyllaDB not available".to_string())
    }

    /// 更新账户余额
    pub async fn update_account_balance(&self, balance: AccountBalance) -> Result<(), String> {
        let start_time = Instant::now();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.update_account_balance(balance).await?;
            self.update_stats(start_time, true, true, false);
            return Ok(());
        }

        self.update_stats(start_time, false, false, false);
        Err("ScyllaDB not available".to_string())
    }

    /// 获取账户余额
    pub async fn get_account_balance(
        &self,
        user_id: &str,
        asset: &str,
    ) -> Result<Option<AccountBalance>, String> {
        let start_time = Instant::now();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            let result = storage.get_account_balance(user_id, asset).await?;
            self.update_stats(start_time, true, true, false);
            return Ok(result);
        }

        self.update_stats(start_time, false, false, false);
        Err("ScyllaDB not available".to_string())
    }

    /// 执行分析查询
    pub async fn execute_analysis_query(
        &self,
        query: &str,
    ) -> Result<Vec<HashMap<String, String>>, String> {
        let start_time = Instant::now();

        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            let result = storage.execute_analysis_query(query).await?;
            self.update_stats(start_time, true, false, true);
            return Ok(result);
        }

        self.update_stats(start_time, false, false, false);
        Err("ClickHouse not available".to_string())
    }

    /// 获取市场数据统计
    pub async fn get_market_data_stats(
        &self,
        symbol: &str,
        start_time: u64,
        end_time: u64,
    ) -> Result<HashMap<String, f64>, String> {
        let start_instant = Instant::now();

        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            let result = storage
                .get_market_data_stats(symbol, start_time, end_time)
                .await?;
            self.update_stats(start_instant, true, false, true);
            return Ok(result);
        }

        self.update_stats(start_instant, false, false, false);
        Err("ClickHouse not available".to_string())
    }

    /// 获取交易分析统计
    pub async fn get_trade_analysis_stats(
        &self,
        symbol: &str,
        start_time: u64,
        end_time: u64,
    ) -> Result<HashMap<String, f64>, String> {
        let start_instant = Instant::now();

        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            let result = storage
                .get_trade_analysis_stats(symbol, start_time, end_time)
                .await?;
            self.update_stats(start_instant, true, false, true);
            return Ok(result);
        }

        self.update_stats(start_instant, false, false, false);
        Err("ClickHouse not available".to_string())
    }

    /// 转换订单为市场数据
    fn convert_order_to_market_data(&self, order: &OrderData) -> MarketDataRecord {
        MarketDataRecord {
            timestamp: order.created_at,
            symbol: order.symbol.clone(),
            event_type: "Order".to_string(),
            price: order.price.map(|p| p as f64),
            quantity: Some(order.quantity as f64),
            side: Some(order.side.to_string()),
            order_id: Some(order.order_id.to_string()),
            trade_id: None,
            user_id: Some(order.user_id.clone()),
            metadata: HashMap::new(),
        }
    }

    /// 转换交易为分析记录
    fn convert_trade_to_analysis(&self, trade: &TradeData) -> TradeAnalysisRecord {
        TradeAnalysisRecord {
            timestamp: trade.timestamp,
            symbol: trade.symbol.clone(),
            trade_id: trade.trade_id.clone(),
            price: trade.price as f64,
            quantity: trade.quantity as f64,
            side: trade.side.to_string(),
            volume: trade.quantity as f64,
            value: (trade.price * trade.quantity) as f64,
            price_change: 0.0,         // 需要从历史数据计算
            price_change_percent: 0.0, // 需要从历史数据计算
            volatility: 0.0,           // 需要从历史数据计算
            liquidity: 0.0,            // 需要从历史数据计算
            market_impact: 0.0,        // 需要从历史数据计算
        }
    }

    /// 更新统计信息
    fn update_stats(
        &self,
        start_time: Instant,
        success: bool,
        is_scylladb: bool,
        is_clickhouse: bool,
    ) {
        let operation_time = start_time.elapsed().as_nanos() as u64;
        let mut stats = self.stats.lock().unwrap();

        stats.total_operations += 1;

        if success {
            stats.successful_operations += 1;
        } else {
            stats.failed_operations += 1;
        }

        if is_scylladb {
            stats.scylladb_operations += 1;
        }

        if is_clickhouse {
            stats.clickhouse_operations += 1;
        }

        if stats.min_operation_time_ns == 0 || operation_time < stats.min_operation_time_ns {
            stats.min_operation_time_ns = operation_time;
        }

        if operation_time > stats.max_operation_time_ns {
            stats.max_operation_time_ns = operation_time;
        }

        stats.avg_operation_time_ns = (stats.avg_operation_time_ns * (stats.total_operations - 1)
            + operation_time)
            / stats.total_operations;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> StorageManagerStats {
        self.stats.lock().unwrap().clone()
    }

    /// 获取ScyllaDB统计信息
    pub fn get_scylladb_stats(&self) -> Option<super::scylladb::ScyllaDbStats> {
        if let Some(scylladb) = &self.scylladb {
            let storage = scylladb.lock().unwrap();
            Some(storage.get_stats())
        } else {
            None
        }
    }

    /// 获取ClickHouse统计信息
    pub fn get_clickhouse_stats(&self) -> Option<super::clickhouse::ClickHouseStats> {
        if let Some(clickhouse) = &self.clickhouse {
            let storage = clickhouse.lock().unwrap();
            Some(storage.get_stats())
        } else {
            None
        }
    }

    /// 健康检查
    pub async fn health_check(&self) -> Result<HashMap<String, bool>, String> {
        let mut health_status = HashMap::new();

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            let is_healthy = storage.health_check().await.unwrap_or(false);
            health_status.insert("scylladb".to_string(), is_healthy);
        }

        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            let is_healthy = storage.health_check().await.unwrap_or(false);
            health_status.insert("clickhouse".to_string(), is_healthy);
        }

        Ok(health_status)
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// 停止存储管理器
    pub async fn stop(&self) -> Result<(), String> {
        self.is_running
            .store(false, std::sync::atomic::Ordering::Relaxed);

        if let Some(scylladb) = &self.scylladb {
            let mut storage = scylladb.lock().unwrap();
            storage.disconnect().await?;
        }

        if let Some(clickhouse) = &self.clickhouse {
            let mut storage = clickhouse.lock().unwrap();
            storage.disconnect().await?;
        }

        info!("存储管理器已停止");
        Ok(())
    }
}

/// 存储管理器构建器
pub struct StorageManagerBuilder {
    config: StorageManagerConfig,
}

impl StorageManagerBuilder {
    pub fn new() -> Self {
        Self {
            config: StorageManagerConfig::default(),
        }
    }

    pub fn scylladb_config(mut self, config: ScyllaDbConfig) -> Self {
        self.config.scylladb_config = config;
        self
    }

    pub fn clickhouse_config(mut self, config: ClickHouseConfig) -> Self {
        self.config.clickhouse_config = config;
        self
    }

    pub fn storage_strategy(mut self, strategy: StorageStrategy) -> Self {
        self.config.storage_strategy = strategy;
        self
    }

    pub fn enable_cache(mut self, enabled: bool) -> Self {
        self.config.enable_cache = enabled;
        self
    }

    pub fn cache_size(mut self, size: usize) -> Self {
        self.config.cache_size = size;
        self
    }

    pub fn enable_health_check(mut self, enabled: bool) -> Self {
        self.config.enable_health_check = enabled;
        self
    }

    pub fn health_check_interval(mut self, interval: u64) -> Self {
        self.config.health_check_interval = interval;
        self
    }

    pub fn build(self) -> StorageManager {
        StorageManager::new(self.config)
    }
}

impl Default for StorageManagerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pricelevel::{OrderId, Side, TimeInForce};

    #[tokio::test]
    async fn test_storage_manager_initialization() {
        let mut manager = StorageManagerBuilder::new()
            .storage_strategy(StorageStrategy {
                storage_type: StorageType::Hybrid,
                enable_scylladb: true,
                enable_clickhouse: true,
                sync_strategy: SyncStrategy::Async,
                sync_delay_ms: 100,
                batch_sync_size: 1000,
            })
            .build();

        // 注意：这个测试需要实际的ScyllaDB和ClickHouse实例
        // let result = manager.initialize().await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_order_storage() {
        let manager = StorageManagerBuilder::new().build();

        let order = OrderData {
            order_id: OrderId::from_u64(123),
            symbol: "BTC/USD".to_string(),
            side: Side::Buy,
            price: Some(50000),
            quantity: 100,
            filled_quantity: 0,
            remaining_quantity: 100,
            time_in_force: TimeInForce::Gtc,
            status: crate::storage::scylladb::OrderStatus::New,
            created_at: 1234567890,
            updated_at: 1234567890,
            user_id: "user123".to_string(),
            client_order_id: Some("client123".to_string()),
        };

        // 注意：这个测试需要实际的存储实例
        // let result = manager.store_order(order).await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_trade_storage() {
        let manager = StorageManagerBuilder::new().build();

        let trade = TradeData {
            trade_id: "trade123".to_string(),
            order_id: OrderId::from_u64(123),
            symbol: "BTC/USD".to_string(),
            side: Side::Buy,
            price: 50000,
            quantity: 100,
            timestamp: 1234567890,
            maker_order_id: Some(OrderId::from_u64(122)),
            taker_order_id: Some(OrderId::from_u64(123)),
            commission: 0.001,
            commission_asset: "BTC".to_string(),
        };

        // 注意：这个测试需要实际的存储实例
        // let result = manager.store_trade(trade).await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_health_check() {
        let manager = StorageManagerBuilder::new().build();

        // 注意：这个测试需要实际的存储实例
        // let result = manager.health_check().await;
        // assert!(result.is_ok());
    }
}
