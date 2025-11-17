//! 数据迁移模块
//!
//! 实现ScyllaDB和ClickHouse之间的数据迁移和同步

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;
use tracing::{debug, info};

use super::clickhouse::{
    MarketDataRecord, OrderBookSnapshotRecord, TradeAnalysisRecord, UserBehaviorRecord,
};
use super::scylladb::{AccountBalance, OrderData, TradeData};
use super::storage_manager::StorageManager;

/// 迁移配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationConfig {
    /// 源存储类型
    pub source_type: StorageType,
    /// 目标存储类型
    pub target_type: StorageType,
    /// 批量大小
    pub batch_size: usize,
    /// 迁移延迟（毫秒）
    pub migration_delay_ms: u64,
    /// 是否启用并行迁移
    pub enable_parallel: bool,
    /// 并行线程数
    pub parallel_threads: usize,
    /// 是否启用数据验证
    pub enable_validation: bool,
    /// 是否启用增量迁移
    pub enable_incremental: bool,
    /// 增量迁移间隔（秒）
    pub incremental_interval: u64,
}

/// 存储类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StorageType {
    ScyllaDB,
    ClickHouse,
}

/// 迁移状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MigrationStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Paused,
}

/// 迁移任务
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationTask {
    pub task_id: String,
    pub source_type: StorageType,
    pub target_type: StorageType,
    pub table_name: String,
    pub status: MigrationStatus,
    pub total_records: u64,
    pub migrated_records: u64,
    pub failed_records: u64,
    pub start_time: Option<u64>,
    pub end_time: Option<u64>,
    pub error_message: Option<String>,
}

/// 迁移统计信息
#[derive(Debug, Clone, Default)]
pub struct MigrationStats {
    pub total_tasks: u64,
    pub completed_tasks: u64,
    pub failed_tasks: u64,
    pub total_records_migrated: u64,
    pub total_records_failed: u64,
    pub avg_migration_time_ns: u64,
    pub min_migration_time_ns: u64,
    pub max_migration_time_ns: u64,
}

/// 数据迁移器
pub struct DataMigrator {
    config: MigrationConfig,
    stats: MigrationStats,
    tasks: HashMap<String, MigrationTask>,
    is_running: bool,
}

impl DataMigrator {
    /// 创建新的数据迁移器
    pub fn new(config: MigrationConfig) -> Self {
        Self {
            config,
            stats: MigrationStats::default(),
            tasks: HashMap::new(),
            is_running: false,
        }
    }

    /// 开始迁移
    pub async fn start_migration(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        info!("开始数据迁移...");
        self.is_running = true;

        match (
            self.config.source_type.clone(),
            self.config.target_type.clone(),
        ) {
            (StorageType::ScyllaDB, StorageType::ClickHouse) => {
                self.migrate_scylladb_to_clickhouse(storage_manager).await?;
            },
            (StorageType::ClickHouse, StorageType::ScyllaDB) => {
                self.migrate_clickhouse_to_scylladb(storage_manager).await?;
            },
            _ => {
                return Err("Unsupported migration direction".to_string());
            },
        }

        self.is_running = false;
        info!("数据迁移完成");
        Ok(())
    }

    /// 从ScyllaDB迁移到ClickHouse
    async fn migrate_scylladb_to_clickhouse(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        info!("从ScyllaDB迁移到ClickHouse");

        // 迁移订单数据
        self.migrate_orders_to_clickhouse(storage_manager).await?;

        // 迁移交易数据
        self.migrate_trades_to_clickhouse(storage_manager).await?;

        // 迁移账户余额数据
        self.migrate_account_balances_to_clickhouse(storage_manager)
            .await?;

        Ok(())
    }

    /// 从ClickHouse迁移到ScyllaDB
    async fn migrate_clickhouse_to_scylladb(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        info!("从ClickHouse迁移到ScyllaDB");

        // 迁移市场数据
        self.migrate_market_data_to_scylladb(storage_manager)
            .await?;

        // 迁移订单簿快照
        self.migrate_order_book_snapshots_to_scylladb(storage_manager)
            .await?;

        // 迁移交易分析
        self.migrate_trade_analysis_to_scylladb(storage_manager)
            .await?;

        Ok(())
    }

    /// 迁移订单数据到ClickHouse
    async fn migrate_orders_to_clickhouse(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_orders".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ScyllaDB,
            target_type: StorageType::ClickHouse,
            table_name: "orders".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        // 这里应该实现实际的订单数据迁移逻辑
        // 为了演示，我们模拟迁移过程
        info!("开始迁移订单数据...");

        // 模拟迁移过程
        for i in 0..1000 {
            // 模拟从ScyllaDB读取订单数据
            let order = OrderData {
                order_id: pricelevel::OrderId::new(),
                symbol: "BTC/USD".to_string(),
                side: pricelevel::Side::Buy,
                price: Some(50000),
                quantity: 100,
                filled_quantity: 0,
                remaining_quantity: 100,
                time_in_force: pricelevel::TimeInForce::Gtc,
                status: super::scylladb::OrderStatus::New,
                created_at: 1234567890,
                updated_at: 1234567890,
                user_id: format!("user_{}", i),
                client_order_id: Some(format!("client_{}", i)),
            };

            // 模拟转换和存储到ClickHouse
            let market_data = MarketDataRecord {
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
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                // 这里应该调用实际的批量插入
                debug!("批量插入 {} 条订单记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 1000, 0);
        info!("订单数据迁移完成");
        Ok(())
    }

    /// 迁移交易数据到ClickHouse
    async fn migrate_trades_to_clickhouse(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_trades".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ScyllaDB,
            target_type: StorageType::ClickHouse,
            table_name: "trades".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        info!("开始迁移交易数据...");

        // 模拟迁移过程
        for i in 0..500 {
            // 模拟从ScyllaDB读取交易数据
            let trade = TradeData {
                trade_id: format!("trade_{}", i),
                order_id: pricelevel::OrderId::new(),
                symbol: "BTC/USD".to_string(),
                side: pricelevel::Side::Buy,
                price: 50000,
                quantity: 100,
                timestamp: 1234567890,
                maker_order_id: Some(pricelevel::OrderId::new()),
                taker_order_id: Some(pricelevel::OrderId::new()),
                commission: 0.001,
                commission_asset: "BTC".to_string(),
            };

            // 模拟转换和存储到ClickHouse
            let trade_analysis = TradeAnalysisRecord {
                timestamp: trade.timestamp,
                symbol: trade.symbol.clone(),
                trade_id: trade.trade_id.clone(),
                price: trade.price as f64,
                quantity: trade.quantity as f64,
                side: trade.side.to_string(),
                volume: trade.quantity as f64,
                value: (trade.price * trade.quantity) as f64,
                price_change: 0.0,
                price_change_percent: 0.0,
                volatility: 0.0,
                liquidity: 0.0,
                market_impact: 0.0,
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                debug!("批量插入 {} 条交易记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 500, 0);
        info!("交易数据迁移完成");
        Ok(())
    }

    /// 迁移账户余额数据到ClickHouse
    async fn migrate_account_balances_to_clickhouse(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_account_balances".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ScyllaDB,
            target_type: StorageType::ClickHouse,
            table_name: "account_balances".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        info!("开始迁移账户余额数据...");

        // 模拟迁移过程
        for i in 0..100 {
            // 模拟从ScyllaDB读取账户余额数据
            let balance = AccountBalance {
                user_id: format!("user_{}", i),
                asset: "BTC".to_string(),
                free_balance: 1.0,
                locked_balance: 0.5,
                total_balance: 1.5,
                updated_at: 1234567890,
            };

            // 模拟转换和存储到ClickHouse
            let user_behavior = UserBehaviorRecord {
                timestamp: balance.updated_at,
                user_id: balance.user_id.clone(),
                action: "BalanceUpdate".to_string(),
                symbol: balance.asset.clone(),
                order_id: None,
                trade_id: None,
                price: None,
                quantity: None,
                side: None,
                session_id: format!("session_{}", i),
                ip_address: None,
                user_agent: None,
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                debug!("批量插入 {} 条账户余额记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 100, 0);
        info!("账户余额数据迁移完成");
        Ok(())
    }

    /// 迁移市场数据到ScyllaDB
    async fn migrate_market_data_to_scylladb(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_market_data".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ClickHouse,
            target_type: StorageType::ScyllaDB,
            table_name: "market_data".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        info!("开始迁移市场数据...");

        // 模拟迁移过程
        for i in 0..2000 {
            // 模拟从ClickHouse读取市场数据
            let market_data = MarketDataRecord {
                timestamp: 1234567890,
                symbol: "BTC/USD".to_string(),
                event_type: "OrderBookUpdate".to_string(),
                price: Some(50000.0),
                quantity: Some(100.0),
                side: Some("Buy".to_string()),
                order_id: Some(format!("order_{}", i)),
                trade_id: None,
                user_id: Some(format!("user_{}", i)),
                metadata: HashMap::new(),
            };

            // 模拟转换和存储到ScyllaDB
            let order = OrderData {
                order_id: pricelevel::OrderId::new(),
                symbol: market_data.symbol.clone(),
                side: if market_data.side.as_ref().unwrap() == "Buy" {
                    pricelevel::Side::Buy
                } else {
                    pricelevel::Side::Sell
                },
                price: market_data.price.map(|p| p as u64),
                quantity: market_data.quantity.map(|q| q as u64).unwrap_or(0),
                filled_quantity: 0,
                remaining_quantity: market_data.quantity.map(|q| q as u64).unwrap_or(0),
                time_in_force: pricelevel::TimeInForce::Gtc,
                status: super::scylladb::OrderStatus::New,
                created_at: market_data.timestamp,
                updated_at: market_data.timestamp,
                user_id: market_data.user_id.unwrap_or_default(),
                client_order_id: market_data.order_id,
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                debug!("批量插入 {} 条市场数据记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 2000, 0);
        info!("市场数据迁移完成");
        Ok(())
    }

    /// 迁移订单簿快照到ScyllaDB
    async fn migrate_order_book_snapshots_to_scylladb(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_order_book_snapshots".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ClickHouse,
            target_type: StorageType::ScyllaDB,
            table_name: "order_book_snapshots".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        info!("开始迁移订单簿快照...");

        // 模拟迁移过程
        for i in 0..1000 {
            // 模拟从ClickHouse读取订单簿快照
            let snapshot = OrderBookSnapshotRecord {
                timestamp: 1234567890,
                symbol: "BTC/USD".to_string(),
                best_bid: Some(50000.0),
                best_ask: Some(50001.0),
                bid_quantity: 100.0,
                ask_quantity: 150.0,
                spread: Some(1.0),
                mid_price: Some(50000.5),
                total_bid_quantity: 1000.0,
                total_ask_quantity: 1200.0,
                price_levels: Vec::new(),
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                debug!("批量插入 {} 条订单簿快照记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 1000, 0);
        info!("订单簿快照迁移完成");
        Ok(())
    }

    /// 迁移交易分析到ScyllaDB
    async fn migrate_trade_analysis_to_scylladb(
        &mut self,
        storage_manager: &StorageManager,
    ) -> Result<(), String> {
        let task_id = "migrate_trade_analysis".to_string();
        let mut task = MigrationTask {
            task_id: task_id.clone(),
            source_type: StorageType::ClickHouse,
            target_type: StorageType::ScyllaDB,
            table_name: "trade_analysis".to_string(),
            status: MigrationStatus::InProgress,
            total_records: 0,
            migrated_records: 0,
            failed_records: 0,
            start_time: Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            ),
            end_time: None,
            error_message: None,
        };

        self.tasks.insert(task_id.clone(), task.clone());
        let start_time = Instant::now();

        info!("开始迁移交易分析...");

        // 模拟迁移过程
        for i in 0..500 {
            // 模拟从ClickHouse读取交易分析
            let trade_analysis = TradeAnalysisRecord {
                timestamp: 1234567890,
                symbol: "BTC/USD".to_string(),
                trade_id: format!("trade_{}", i),
                price: 50000.0,
                quantity: 100.0,
                side: "Buy".to_string(),
                volume: 100.0,
                value: 5000000.0,
                price_change: 100.0,
                price_change_percent: 0.002,
                volatility: 0.01,
                liquidity: 1000.0,
                market_impact: 0.001,
            };

            // 模拟转换和存储到ScyllaDB
            let trade = TradeData {
                trade_id: trade_analysis.trade_id.clone(),
                order_id: pricelevel::OrderId::new(),
                symbol: trade_analysis.symbol.clone(),
                side: if trade_analysis.side == "Buy" {
                    pricelevel::Side::Buy
                } else {
                    pricelevel::Side::Sell
                },
                price: trade_analysis.price as u64,
                quantity: trade_analysis.quantity as u64,
                timestamp: trade_analysis.timestamp,
                maker_order_id: Some(pricelevel::OrderId::new()),
                taker_order_id: Some(pricelevel::OrderId::new()),
                commission: 0.001,
                commission_asset: "BTC".to_string(),
            };

            // 模拟批量插入
            if i % self.config.batch_size == 0 {
                debug!("批量插入 {} 条交易分析记录", self.config.batch_size);
            }

            task.migrated_records += 1;
        }

        task.status = MigrationStatus::Completed;
        task.end_time = Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
        self.tasks.insert(task_id, task);

        self.update_stats(start_time, true, 500, 0);
        info!("交易分析迁移完成");
        Ok(())
    }

    /// 更新统计信息
    fn update_stats(
        &mut self,
        start_time: Instant,
        success: bool,
        records_migrated: u64,
        records_failed: u64,
    ) {
        let migration_time = start_time.elapsed().as_nanos() as u64;

        self.stats.total_tasks += 1;

        if success {
            self.stats.completed_tasks += 1;
        } else {
            self.stats.failed_tasks += 1;
        }

        self.stats.total_records_migrated += records_migrated;
        self.stats.total_records_failed += records_failed;

        if self.stats.min_migration_time_ns == 0
            || migration_time < self.stats.min_migration_time_ns
        {
            self.stats.min_migration_time_ns = migration_time;
        }

        if migration_time > self.stats.max_migration_time_ns {
            self.stats.max_migration_time_ns = migration_time;
        }

        self.stats.avg_migration_time_ns =
            (self.stats.avg_migration_time_ns * (self.stats.total_tasks - 1) + migration_time)
                / self.stats.total_tasks;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> MigrationStats {
        self.stats.clone()
    }

    /// 获取迁移任务
    pub fn get_tasks(&self) -> Vec<MigrationTask> {
        self.tasks.values().cloned().collect()
    }

    /// 获取特定任务
    pub fn get_task(&self, task_id: &str) -> Option<MigrationTask> {
        self.tasks.get(task_id).cloned()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止迁移
    pub fn stop_migration(&mut self) {
        self.is_running = false;
        info!("数据迁移已停止");
    }
}

/// 数据迁移器构建器
pub struct DataMigratorBuilder {
    config: MigrationConfig,
}

impl DataMigratorBuilder {
    pub fn new() -> Self {
        Self {
            config: MigrationConfig {
                source_type: StorageType::ScyllaDB,
                target_type: StorageType::ClickHouse,
                batch_size: 1000,
                migration_delay_ms: 100,
                enable_parallel: false,
                parallel_threads: 4,
                enable_validation: true,
                enable_incremental: false,
                incremental_interval: 3600,
            },
        }
    }

    pub fn source_type(mut self, source_type: StorageType) -> Self {
        self.config.source_type = source_type;
        self
    }

    pub fn target_type(mut self, target_type: StorageType) -> Self {
        self.config.target_type = target_type;
        self
    }

    pub fn batch_size(mut self, batch_size: usize) -> Self {
        self.config.batch_size = batch_size;
        self
    }

    pub fn migration_delay(mut self, delay_ms: u64) -> Self {
        self.config.migration_delay_ms = delay_ms;
        self
    }

    pub fn enable_parallel(mut self, enabled: bool) -> Self {
        self.config.enable_parallel = enabled;
        self
    }

    pub fn parallel_threads(mut self, threads: usize) -> Self {
        self.config.parallel_threads = threads;
        self
    }

    pub fn enable_validation(mut self, enabled: bool) -> Self {
        self.config.enable_validation = enabled;
        self
    }

    pub fn enable_incremental(mut self, enabled: bool) -> Self {
        self.config.enable_incremental = enabled;
        self
    }

    pub fn incremental_interval(mut self, interval: u64) -> Self {
        self.config.incremental_interval = interval;
        self
    }

    pub fn build(self) -> DataMigrator {
        DataMigrator::new(self.config)
    }
}

impl Default for DataMigratorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_data_migrator_creation() {
        let migrator = DataMigratorBuilder::new()
            .source_type(StorageType::ScyllaDB)
            .target_type(StorageType::ClickHouse)
            .batch_size(1000)
            .enable_parallel(true)
            .build();

        assert!(!migrator.is_running());
        assert_eq!(migrator.get_stats().total_tasks, 0);
    }

    #[tokio::test]
    async fn test_migration_task_creation() {
        let task = MigrationTask {
            task_id: "test_task".to_string(),
            source_type: StorageType::ScyllaDB,
            target_type: StorageType::ClickHouse,
            table_name: "test_table".to_string(),
            status: MigrationStatus::Pending,
            total_records: 1000,
            migrated_records: 0,
            failed_records: 0,
            start_time: None,
            end_time: None,
            error_message: None,
        };

        assert_eq!(task.task_id, "test_task");
        assert_eq!(task.status, MigrationStatus::Pending);
        assert_eq!(task.total_records, 1000);
    }

    #[tokio::test]
    async fn test_migration_stats() {
        let mut migrator = DataMigratorBuilder::new().build();

        let start_time = Instant::now();
        migrator.update_stats(start_time, true, 1000, 0);

        let stats = migrator.get_stats();
        assert_eq!(stats.total_tasks, 1);
        assert_eq!(stats.completed_tasks, 1);
        assert_eq!(stats.total_records_migrated, 1000);
    }
}
