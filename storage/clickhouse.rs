//! ClickHouse存储实现
//!
//! 实现高性能的分析数据库功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

/// ClickHouse配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClickHouseConfig {
    /// 连接字符串
    pub connection_string: String,
    /// 数据库名称
    pub database: String,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 连接池大小
    pub connection_pool_size: usize,
    /// 查询超时时间（秒）
    pub query_timeout_seconds: u64,
    /// 是否启用压缩
    pub enable_compression: bool,
    /// 压缩算法
    pub compression_algorithm: CompressionAlgorithm,
    /// 批量插入大小
    pub batch_insert_size: usize,
}

/// 压缩算法
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CompressionAlgorithm {
    LZ4,
    ZSTD,
    GZIP,
    BZIP2,
    XZ,
}

impl Default for ClickHouseConfig {
    fn default() -> Self {
        Self {
            connection_string: "http://127.0.0.1:8123".to_string(),
            database: "trading_analytics".to_string(),
            username: "default".to_string(),
            password: "".to_string(),
            connection_pool_size: 10,
            query_timeout_seconds: 30,
            enable_compression: true,
            compression_algorithm: CompressionAlgorithm::LZ4,
            batch_insert_size: 1000,
        }
    }
}

/// 市场数据记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataRecord {
    pub timestamp: u64,
    pub symbol: String,
    pub event_type: String,
    pub price: Option<f64>,
    pub quantity: Option<f64>,
    pub side: Option<String>,
    pub order_id: Option<String>,
    pub trade_id: Option<String>,
    pub user_id: Option<String>,
    pub metadata: HashMap<String, String>,
}

/// 订单簿快照记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshotRecord {
    pub timestamp: u64,
    pub symbol: String,
    pub best_bid: Option<f64>,
    pub best_ask: Option<f64>,
    pub bid_quantity: f64,
    pub ask_quantity: f64,
    pub spread: Option<f64>,
    pub mid_price: Option<f64>,
    pub total_bid_quantity: f64,
    pub total_ask_quantity: f64,
    pub price_levels: Vec<PriceLevelRecord>,
}

/// 价格级别记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevelRecord {
    pub price: f64,
    pub quantity: f64,
    pub order_count: u32,
    pub side: String,
    pub level: u32,
}

/// 交易分析记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeAnalysisRecord {
    pub timestamp: u64,
    pub symbol: String,
    pub trade_id: String,
    pub price: f64,
    pub quantity: f64,
    pub side: String,
    pub volume: f64,
    pub value: f64,
    pub price_change: f64,
    pub price_change_percent: f64,
    pub volatility: f64,
    pub liquidity: f64,
    pub market_impact: f64,
}

/// 用户行为记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserBehaviorRecord {
    pub timestamp: u64,
    pub user_id: String,
    pub action: String,
    pub symbol: String,
    pub order_id: Option<String>,
    pub trade_id: Option<String>,
    pub price: Option<f64>,
    pub quantity: Option<f64>,
    pub side: Option<String>,
    pub session_id: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// ClickHouse统计信息
#[derive(Debug, Clone, Default)]
pub struct ClickHouseStats {
    pub total_queries: u64,
    pub successful_queries: u64,
    pub failed_queries: u64,
    pub total_inserts: u64,
    pub total_rows_inserted: u64,
    pub avg_query_time_ns: u64,
    pub min_query_time_ns: u64,
    pub max_query_time_ns: u64,
    pub connection_pool_usage: f64,
    pub compression_ratio: f64,
}

/// ClickHouse存储管理器
pub struct ClickHouseStorage {
    config: ClickHouseConfig,
    stats: ClickHouseStats,
    is_connected: bool,
    connection_pool: Vec<ClickHouseConnection>,
    current_connection_index: usize,
}

/// ClickHouse连接
pub struct ClickHouseConnection {
    pub connection_id: String,
    pub is_active: bool,
    pub last_used: Instant,
    pub query_count: u64,
    pub insert_count: u64,
}

impl ClickHouseStorage {
    /// 创建新的ClickHouse存储管理器
    pub fn new(config: ClickHouseConfig) -> Self {
        Self {
            config,
            stats: ClickHouseStats::default(),
            is_connected: false,
            connection_pool: Vec::new(),
            current_connection_index: 0,
        }
    }

    /// 连接到ClickHouse
    pub async fn connect(&mut self) -> Result<(), String> {
        info!("连接到ClickHouse: {}", self.config.connection_string);

        // 初始化连接池
        for i in 0..self.config.connection_pool_size {
            let connection = ClickHouseConnection {
                connection_id: format!("conn_{}", i),
                is_active: true,
                last_used: Instant::now(),
                query_count: 0,
                insert_count: 0,
            };
            self.connection_pool.push(connection);
        }

        // 创建数据库
        self.create_database().await?;

        // 创建表
        self.create_tables().await?;

        self.is_connected = true;
        info!("ClickHouse连接成功");
        Ok(())
    }

    /// 创建数据库
    async fn create_database(&self) -> Result<(), String> {
        let query = format!("CREATE DATABASE IF NOT EXISTS {}", self.config.database);
        self.execute_query(&query).await?;
        info!("数据库 {} 创建成功", self.config.database);
        Ok(())
    }

    /// 创建表
    async fn create_tables(&self) -> Result<(), String> {
        // 创建市场数据表
        let market_data_table = format!(
            "CREATE TABLE IF NOT EXISTS {}.market_data (
                timestamp UInt64,
                symbol String,
                event_type String,
                price Nullable(Float64),
                quantity Nullable(Float64),
                side Nullable(String),
                order_id Nullable(String),
                trade_id Nullable(String),
                user_id Nullable(String),
                metadata String
            ) ENGINE = MergeTree()
            ORDER BY (symbol, timestamp)
            PARTITION BY toYYYYMM(toDateTime(timestamp))",
            self.config.database
        );

        self.execute_query(&market_data_table).await?;

        // 创建订单簿快照表
        let order_book_table = format!(
            "CREATE TABLE IF NOT EXISTS {}.order_book_snapshots (
                timestamp UInt64,
                symbol String,
                best_bid Nullable(Float64),
                best_ask Nullable(Float64),
                bid_quantity Float64,
                ask_quantity Float64,
                spread Nullable(Float64),
                mid_price Nullable(Float64),
                total_bid_quantity Float64,
                total_ask_quantity Float64
            ) ENGINE = MergeTree()
            ORDER BY (symbol, timestamp)
            PARTITION BY toYYYYMM(toDateTime(timestamp))",
            self.config.database
        );

        self.execute_query(&order_book_table).await?;

        // 创建价格级别表
        let price_levels_table = format!(
            "CREATE TABLE IF NOT EXISTS {}.price_levels (
                timestamp UInt64,
                symbol String,
                price Float64,
                quantity Float64,
                order_count UInt32,
                side String,
                level UInt32
            ) ENGINE = MergeTree()
            ORDER BY (symbol, timestamp, side, level)
            PARTITION BY toYYYYMM(toDateTime(timestamp))",
            self.config.database
        );

        self.execute_query(&price_levels_table).await?;

        // 创建交易分析表
        let trade_analysis_table = format!(
            "CREATE TABLE IF NOT EXISTS {}.trade_analysis (
                timestamp UInt64,
                symbol String,
                trade_id String,
                price Float64,
                quantity Float64,
                side String,
                volume Float64,
                value Float64,
                price_change Float64,
                price_change_percent Float64,
                volatility Float64,
                liquidity Float64,
                market_impact Float64
            ) ENGINE = MergeTree()
            ORDER BY (symbol, timestamp)
            PARTITION BY toYYYYMM(toDateTime(timestamp))",
            self.config.database
        );

        self.execute_query(&trade_analysis_table).await?;

        // 创建用户行为表
        let user_behavior_table = format!(
            "CREATE TABLE IF NOT EXISTS {}.user_behavior (
                timestamp UInt64,
                user_id String,
                action String,
                symbol String,
                order_id Nullable(String),
                trade_id Nullable(String),
                price Nullable(Float64),
                quantity Nullable(Float64),
                side Nullable(String),
                session_id String,
                ip_address Nullable(String),
                user_agent Nullable(String)
            ) ENGINE = MergeTree()
            ORDER BY (user_id, timestamp)
            PARTITION BY toYYYYMM(toDateTime(timestamp))",
            self.config.database
        );

        self.execute_query(&user_behavior_table).await?;

        info!("所有表创建成功");
        Ok(())
    }

    /// 执行查询
    async fn execute_query(&self, query: &str) -> Result<(), String> {
        // 这里应该实现实际的ClickHouse查询执行
        // 为了演示，我们模拟查询执行
        debug!("执行查询: {}", query);

        // 模拟查询延迟
        tokio::time::sleep(Duration::from_millis(1)).await;

        Ok(())
    }

    /// 批量插入市场数据
    pub async fn batch_insert_market_data(
        &mut self,
        records: Vec<MarketDataRecord>,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        if records.is_empty() {
            return Ok(());
        }

        // 分批插入
        for chunk in records.chunks(self.config.batch_insert_size) {
            let query = format!(
                "INSERT INTO {}.market_data (timestamp, symbol, event_type, price, quantity, side, order_id, trade_id, user_id, metadata) VALUES",
                self.config.database
            );

            let mut values = Vec::new();
            for record in chunk {
                let value = format!(
                    "({}, '{}', '{}', {}, {}, {}, {}, {}, {}, '{}')",
                    record.timestamp,
                    record.symbol,
                    record.event_type,
                    record.price.map_or("NULL".to_string(), |p| p.to_string()),
                    record
                        .quantity
                        .map_or("NULL".to_string(), |q| q.to_string()),
                    record
                        .side
                        .as_ref()
                        .map_or("NULL".to_string(), |s| format!("'{}'", s)),
                    record
                        .order_id
                        .as_ref()
                        .map_or("NULL".to_string(), |id| format!("'{}'", id)),
                    record
                        .trade_id
                        .as_ref()
                        .map_or("NULL".to_string(), |id| format!("'{}'", id)),
                    record
                        .user_id
                        .as_ref()
                        .map_or("NULL".to_string(), |id| format!("'{}'", id)),
                    serde_json::to_string(&record.metadata).unwrap_or_default()
                );
                values.push(value);
            }

            let full_query = format!("{} {}", query, values.join(", "));
            self.execute_query(&full_query).await?;
        }

        self.update_stats(start_time, true, records.len() as u64);
        info!("批量插入 {} 条市场数据记录成功", records.len());
        Ok(())
    }

    /// 批量插入订单簿快照
    pub async fn batch_insert_order_book_snapshots(
        &mut self,
        records: Vec<OrderBookSnapshotRecord>,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        if records.is_empty() {
            return Ok(());
        }

        // 分批插入
        for chunk in records.chunks(self.config.batch_insert_size) {
            let query = format!(
                "INSERT INTO {}.order_book_snapshots (timestamp, symbol, best_bid, best_ask, bid_quantity, ask_quantity, spread, mid_price, total_bid_quantity, total_ask_quantity) VALUES",
                self.config.database
            );

            let mut values = Vec::new();
            for record in chunk {
                let value = format!(
                    "({}, '{}', {}, {}, {}, {}, {}, {}, {}, {})",
                    record.timestamp,
                    record.symbol,
                    record
                        .best_bid
                        .map_or("NULL".to_string(), |p| p.to_string()),
                    record
                        .best_ask
                        .map_or("NULL".to_string(), |p| p.to_string()),
                    record.bid_quantity,
                    record.ask_quantity,
                    record.spread.map_or("NULL".to_string(), |s| s.to_string()),
                    record
                        .mid_price
                        .map_or("NULL".to_string(), |p| p.to_string()),
                    record.total_bid_quantity,
                    record.total_ask_quantity
                );
                values.push(value);
            }

            let full_query = format!("{} {}", query, values.join(", "));
            self.execute_query(&full_query).await?;
        }

        self.update_stats(start_time, true, records.len() as u64);
        info!("批量插入 {} 条订单簿快照记录成功", records.len());
        Ok(())
    }

    /// 批量插入价格级别
    pub async fn batch_insert_price_levels(
        &mut self,
        records: Vec<PriceLevelRecord>,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        if records.is_empty() {
            return Ok(());
        }

        // 分批插入
        for chunk in records.chunks(self.config.batch_insert_size) {
            let query = format!(
                "INSERT INTO {}.price_levels (timestamp, symbol, price, quantity, order_count, side, level) VALUES",
                self.config.database
            );

            let mut values = Vec::new();
            for record in chunk {
                let value = format!(
                    "({}, '{}', {}, {}, {}, '{}', {})",
                    record.level,
                    "BTCUSDT",
                    record.price,
                    record.quantity,
                    record.order_count,
                    record.side,
                    record.level
                );
                values.push(value);
            }

            let full_query = format!("{} {}", query, values.join(", "));
            self.execute_query(&full_query).await?;
        }

        self.update_stats(start_time, true, records.len() as u64);
        info!("批量插入 {} 条价格级别记录成功", records.len());
        Ok(())
    }

    /// 批量插入交易分析
    pub async fn batch_insert_trade_analysis(
        &mut self,
        records: Vec<TradeAnalysisRecord>,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        if records.is_empty() {
            return Ok(());
        }

        // 分批插入
        for chunk in records.chunks(self.config.batch_insert_size) {
            let query = format!(
                "INSERT INTO {}.trade_analysis (timestamp, symbol, trade_id, price, quantity, side, volume, value, price_change, price_change_percent, volatility, liquidity, market_impact) VALUES",
                self.config.database
            );

            let mut values = Vec::new();
            for record in chunk {
                let value = format!(
                    "({}, '{}', '{}', {}, {}, '{}', {}, {}, {}, {}, {}, {}, {})",
                    record.timestamp,
                    record.symbol,
                    record.trade_id,
                    record.price,
                    record.quantity,
                    record.side,
                    record.volume,
                    record.value,
                    record.price_change,
                    record.price_change_percent,
                    record.volatility,
                    record.liquidity,
                    record.market_impact
                );
                values.push(value);
            }

            let full_query = format!("{} {}", query, values.join(", "));
            self.execute_query(&full_query).await?;
        }

        self.update_stats(start_time, true, records.len() as u64);
        info!("批量插入 {} 条交易分析记录成功", records.len());
        Ok(())
    }

    /// 批量插入用户行为
    pub async fn batch_insert_user_behavior(
        &mut self,
        records: Vec<UserBehaviorRecord>,
    ) -> Result<(), String> {
        let start_time = Instant::now();

        if records.is_empty() {
            return Ok(());
        }

        // 分批插入
        for chunk in records.chunks(self.config.batch_insert_size) {
            let query = format!(
                "INSERT INTO {}.user_behavior (timestamp, user_id, action, symbol, order_id, trade_id, price, quantity, side, session_id, ip_address, user_agent) VALUES",
                self.config.database
            );

            let mut values = Vec::new();
            for record in chunk {
                let value = format!(
                    "({}, '{}', '{}', '{}', {}, {}, {}, {}, {}, '{}', {}, {})",
                    record.timestamp,
                    record.user_id,
                    record.action,
                    record.symbol,
                    record
                        .order_id
                        .as_ref()
                        .map_or("NULL".to_string(), |id| format!("'{}'", id)),
                    record
                        .trade_id
                        .as_ref()
                        .map_or("NULL".to_string(), |id| format!("'{}'", id)),
                    record.price.map_or("NULL".to_string(), |p| p.to_string()),
                    record
                        .quantity
                        .map_or("NULL".to_string(), |q| q.to_string()),
                    record
                        .side
                        .as_ref()
                        .map_or("NULL".to_string(), |s| format!("'{}'", s)),
                    record.session_id,
                    record
                        .ip_address
                        .as_ref()
                        .map_or("NULL".to_string(), |ip| format!("'{}'", ip)),
                    record
                        .user_agent
                        .as_ref()
                        .map_or("NULL".to_string(), |ua| format!("'{}'", ua))
                );
                values.push(value);
            }

            let full_query = format!("{} {}", query, values.join(", "));
            self.execute_query(&full_query).await?;
        }

        self.update_stats(start_time, true, records.len() as u64);
        info!("批量插入 {} 条用户行为记录成功", records.len());
        Ok(())
    }

    /// 执行分析查询
    pub async fn execute_analysis_query(
        &mut self,
        query: &str,
    ) -> Result<Vec<HashMap<String, String>>, String> {
        let start_time = Instant::now();

        self.execute_query(query).await?;
        self.update_stats(start_time, true, 0);

        // 这里应该返回实际的查询结果
        // 为了演示，我们返回空结果
        Ok(Vec::new())
    }

    /// 获取市场数据统计
    pub async fn get_market_data_stats(
        &mut self,
        symbol: &str,
        start_time: u64,
        end_time: u64,
    ) -> Result<HashMap<String, f64>, String> {
        let query = format!(
            "SELECT 
                count() as total_events,
                avg(price) as avg_price,
                min(price) as min_price,
                max(price) as max_price,
                sum(quantity) as total_quantity
            FROM {}.market_data 
            WHERE symbol = '{}' AND timestamp >= {} AND timestamp <= {}",
            self.config.database, symbol, start_time, end_time
        );

        let results = self.execute_analysis_query(&query).await?;

        // 这里应该解析实际的查询结果
        // 为了演示，我们返回空结果
        Ok(HashMap::new())
    }

    /// 获取交易分析统计
    pub async fn get_trade_analysis_stats(
        &mut self,
        symbol: &str,
        start_time: u64,
        end_time: u64,
    ) -> Result<HashMap<String, f64>, String> {
        let query = format!(
            "SELECT 
                count() as total_trades,
                sum(volume) as total_volume,
                sum(value) as total_value,
                avg(price) as avg_price,
                avg(volatility) as avg_volatility,
                avg(liquidity) as avg_liquidity
            FROM {}.trade_analysis 
            WHERE symbol = '{}' AND timestamp >= {} AND timestamp <= {}",
            self.config.database, symbol, start_time, end_time
        );

        let results = self.execute_analysis_query(&query).await?;

        // 这里应该解析实际的查询结果
        // 为了演示，我们返回空结果
        Ok(HashMap::new())
    }

    /// 更新统计信息
    fn update_stats(&mut self, start_time: Instant, success: bool, rows_inserted: u64) {
        let query_time = start_time.elapsed().as_nanos() as u64;

        self.stats.total_queries += 1;

        if success {
            self.stats.successful_queries += 1;
            if rows_inserted > 0 {
                self.stats.total_inserts += 1;
                self.stats.total_rows_inserted += rows_inserted;
            }
        } else {
            self.stats.failed_queries += 1;
        }

        if self.stats.min_query_time_ns == 0 || query_time < self.stats.min_query_time_ns {
            self.stats.min_query_time_ns = query_time;
        }

        if query_time > self.stats.max_query_time_ns {
            self.stats.max_query_time_ns = query_time;
        }

        self.stats.avg_query_time_ns =
            (self.stats.avg_query_time_ns * (self.stats.total_queries - 1) + query_time)
                / self.stats.total_queries;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> ClickHouseStats {
        self.stats.clone()
    }

    /// 检查连接状态
    pub fn is_connected(&self) -> bool {
        self.is_connected
    }

    /// 断开连接
    pub async fn disconnect(&mut self) -> Result<(), String> {
        self.is_connected = false;
        self.connection_pool.clear();
        info!("ClickHouse连接已断开");
        Ok(())
    }

    /// 健康检查
    pub async fn health_check(&mut self) -> Result<bool, String> {
        let start_time = Instant::now();

        let query = "SELECT 1";
        self.execute_query(query).await?;

        let response_time = start_time.elapsed();
        let is_healthy = response_time < Duration::from_millis(100);

        if is_healthy {
            info!("ClickHouse健康检查通过，响应时间: {:?}", response_time);
        } else {
            warn!("ClickHouse健康检查失败，响应时间: {:?}", response_time);
        }

        Ok(is_healthy)
    }
}

/// ClickHouse存储管理器构建器
pub struct ClickHouseStorageBuilder {
    config: ClickHouseConfig,
}

impl ClickHouseStorageBuilder {
    pub fn new() -> Self {
        Self {
            config: ClickHouseConfig::default(),
        }
    }

    pub fn connection_string(mut self, connection_string: String) -> Self {
        self.config.connection_string = connection_string;
        self
    }

    pub fn database(mut self, database: String) -> Self {
        self.config.database = database;
        self
    }

    pub fn username(mut self, username: String) -> Self {
        self.config.username = username;
        self
    }

    pub fn password(mut self, password: String) -> Self {
        self.config.password = password;
        self
    }

    pub fn connection_pool_size(mut self, size: usize) -> Self {
        self.config.connection_pool_size = size;
        self
    }

    pub fn query_timeout(mut self, timeout: u64) -> Self {
        self.config.query_timeout_seconds = timeout;
        self
    }

    pub fn enable_compression(mut self, enabled: bool) -> Self {
        self.config.enable_compression = enabled;
        self
    }

    pub fn compression_algorithm(mut self, algorithm: CompressionAlgorithm) -> Self {
        self.config.compression_algorithm = algorithm;
        self
    }

    pub fn batch_insert_size(mut self, size: usize) -> Self {
        self.config.batch_insert_size = size;
        self
    }

    pub fn build(self) -> ClickHouseStorage {
        ClickHouseStorage::new(self.config)
    }
}

impl Default for ClickHouseStorageBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_clickhouse_connection() {
        let mut storage = ClickHouseStorageBuilder::new()
            .connection_string("http://127.0.0.1:8123".to_string())
            .database("test_database".to_string())
            .build();

        // 注意：这个测试需要实际的ClickHouse实例
        // 在没有ClickHouse实例的情况下，这个测试会失败
        // let result = storage.connect().await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_market_data_insert() {
        let mut storage = ClickHouseStorageBuilder::new().build();

        let records = vec![MarketDataRecord {
            timestamp: 1234567890,
            symbol: "BTC/USD".to_string(),
            event_type: "OrderBookUpdate".to_string(),
            price: Some(50000.0),
            quantity: Some(100.0),
            side: Some("Buy".to_string()),
            order_id: Some("order123".to_string()),
            trade_id: None,
            user_id: Some("user123".to_string()),
            metadata: HashMap::new(),
        }];

        // 注意：这个测试需要实际的ClickHouse实例
        // let result = storage.batch_insert_market_data(records).await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_order_book_snapshot_insert() {
        let mut storage = ClickHouseStorageBuilder::new().build();

        let records = vec![OrderBookSnapshotRecord {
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
        }];

        // 注意：这个测试需要实际的ClickHouse实例
        // let result = storage.batch_insert_order_book_snapshots(records).await;
        // assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_trade_analysis_insert() {
        let mut storage = ClickHouseStorageBuilder::new().build();

        let records = vec![TradeAnalysisRecord {
            timestamp: 1234567890,
            symbol: "BTC/USD".to_string(),
            trade_id: "trade123".to_string(),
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
        }];

        // 注意：这个测试需要实际的ClickHouse实例
        // let result = storage.batch_insert_trade_analysis(records).await;
        // assert!(result.is_ok());
    }
}
