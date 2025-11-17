//! 状态机
//!
//! 实现Raft状态机

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::{error, info, warn};

use super::raft_consensus::{LogEntry, RaftNode};

/// 状态机配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineConfig {
    /// 状态机类型
    pub state_machine_type: StateMachineType,
    /// 快照间隔（条目数）
    pub snapshot_interval: u64,
    /// 快照阈值（字节）
    pub snapshot_threshold: usize,
    /// 是否启用压缩
    pub enable_compression: bool,
    /// 压缩级别
    pub compression_level: u32,
    /// 是否启用加密
    pub enable_encryption: bool,
    /// 加密密钥
    pub encryption_key: Option<String>,
    /// 是否启用校验和
    pub enable_checksum: bool,
    /// 校验和算法
    pub checksum_algorithm: ChecksumAlgorithm,
}

impl Default for StateMachineConfig {
    fn default() -> Self {
        Self {
            state_machine_type: StateMachineType::OrderBook,
            snapshot_interval: 1000,
            snapshot_threshold: 1024 * 1024, // 1MB
            enable_compression: true,
            compression_level: 6,
            enable_encryption: false,
            encryption_key: None,
            enable_checksum: true,
            checksum_algorithm: ChecksumAlgorithm::Sha256,
        }
    }
}

/// 状态机类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StateMachineType {
    OrderBook,
    TradeHistory,
    UserBalances,
    MarketData,
    Custom(String),
}

/// 校验和算法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChecksumAlgorithm {
    Sha256,
    Sha512,
    Blake3,
    Crc32,
}

/// 状态机操作
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StateMachineOperation {
    /// 添加订单
    AddOrder {
        order_id: u64,
        symbol: String,
        side: String,
        price: u64,
        quantity: u64,
        timestamp: u64,
    },
    /// 取消订单
    CancelOrder {
        order_id: u64,
        symbol: String,
        timestamp: u64,
    },
    /// 执行交易
    ExecuteTrade {
        trade_id: u64,
        order_id: u64,
        symbol: String,
        price: u64,
        quantity: u64,
        timestamp: u64,
    },
    /// 更新余额
    UpdateBalance {
        user_id: u64,
        symbol: String,
        amount: i64,
        timestamp: u64,
    },
    /// 更新市场数据
    UpdateMarketData {
        symbol: String,
        bid_price: u64,
        ask_price: u64,
        volume: u64,
        timestamp: u64,
    },
    /// 自定义操作
    Custom {
        operation_type: String,
        data: Vec<u8>,
        timestamp: u64,
    },
}

/// 状态机状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineState {
    /// 当前状态版本
    pub version: u64,
    /// 最后应用的日志索引
    pub last_applied_index: u64,
    /// 最后应用的日志任期
    pub last_applied_term: u64,
    /// 状态数据
    pub data: HashMap<String, Vec<u8>>,
    /// 状态哈希
    pub state_hash: String,
    /// 最后更新时间
    pub last_updated: u64,
}

/// 状态机快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateMachineSnapshot {
    /// 快照版本
    pub version: u64,
    /// 快照索引
    pub snapshot_index: u64,
    /// 快照任期
    pub snapshot_term: u64,
    /// 快照数据
    pub data: HashMap<String, Vec<u8>>,
    /// 快照哈希
    pub snapshot_hash: String,
    /// 快照大小
    pub snapshot_size: usize,
    /// 创建时间
    pub created_at: u64,
    /// 压缩数据
    pub compressed_data: Option<Vec<u8>>,
    /// 加密数据
    pub encrypted_data: Option<Vec<u8>>,
}

/// 状态机统计信息
#[derive(Debug, Clone, Default)]
pub struct StateMachineStats {
    pub total_operations: u64,
    pub successful_operations: u64,
    pub failed_operations: u64,
    pub total_snapshots: u64,
    pub successful_snapshots: u64,
    pub failed_snapshots: u64,
    pub avg_operation_duration_ms: u64,
    pub min_operation_duration_ms: u64,
    pub max_operation_duration_ms: u64,
    pub avg_snapshot_duration_ms: u64,
    pub min_snapshot_duration_ms: u64,
    pub max_snapshot_duration_ms: u64,
    pub current_state_size: usize,
    pub last_snapshot_size: usize,
}

/// 状态机
pub struct StateMachine {
    config: StateMachineConfig,
    state: Arc<Mutex<StateMachineState>>,
    stats: StateMachineStats,
    is_running: bool,
}

impl StateMachine {
    /// 创建新的状态机
    pub fn new(config: StateMachineConfig) -> Self {
        let state = StateMachineState {
            version: 0,
            last_applied_index: 0,
            last_applied_term: 0,
            data: HashMap::new(),
            state_hash: String::new(),
            last_updated: 0,
        };

        Self {
            config,
            state: Arc::new(Mutex::new(state)),
            stats: StateMachineStats::default(),
            is_running: false,
        }
    }

    /// 启动状态机
    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("State machine is already running".to_string());
        }

        self.is_running = true;
        info!("状态机已启动: type={:?}", self.config.state_machine_type);
        Ok(())
    }

    /// 应用日志条目
    pub fn apply_log_entry(&mut self, node: &mut RaftNode, entry: &LogEntry) -> Result<(), String> {
        if !self.is_running {
            return Err("State machine is not running".to_string());
        }

        let start_time = std::time::Instant::now();

        // 检查日志条目是否已经应用
        if entry.index <= self.state.lock().unwrap().last_applied_index {
            return Ok(());
        }

        // 解析操作
        let operation: StateMachineOperation = match serde_json::from_slice(&entry.data) {
            Ok(op) => op,
            Err(e) => {
                error!("解析状态机操作失败: {}", e);
                return Err(format!("Failed to parse state machine operation: {}", e));
            },
        };

        // 应用操作
        match self.apply_operation(&operation) {
            Ok(_) => {
                // 更新状态
                let mut state = self.state.lock().unwrap();
                state.version += 1;
                state.last_applied_index = entry.index;
                state.last_applied_term = entry.term;
                state.last_updated = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                state.state_hash = self.calculate_state_hash(&state.data);

                // 更新统计信息
                self.stats.total_operations += 1;
                self.stats.successful_operations += 1;

                let duration = start_time.elapsed().as_millis() as u64;
                if self.stats.min_operation_duration_ms == 0
                    || duration < self.stats.min_operation_duration_ms
                {
                    self.stats.min_operation_duration_ms = duration;
                }
                if duration > self.stats.max_operation_duration_ms {
                    self.stats.max_operation_duration_ms = duration;
                }

                self.stats.avg_operation_duration_ms = (self.stats.avg_operation_duration_ms
                    * (self.stats.total_operations - 1)
                    + duration)
                    / self.stats.total_operations;

                info!(
                    "应用日志条目成功: index={}, term={}, operation={:?}",
                    entry.index, entry.term, operation
                );
                Ok(())
            },
            Err(e) => {
                self.stats.total_operations += 1;
                self.stats.failed_operations += 1;
                error!("应用状态机操作失败: {}", e);
                Err(e)
            },
        }
    }

    /// 应用操作
    fn apply_operation(&mut self, operation: &StateMachineOperation) -> Result<(), String> {
        match operation {
            StateMachineOperation::AddOrder {
                order_id,
                symbol,
                side,
                price,
                quantity,
                timestamp,
            } => self.apply_add_order(*order_id, symbol, side, *price, *quantity, *timestamp),
            StateMachineOperation::CancelOrder {
                order_id,
                symbol,
                timestamp,
            } => self.apply_cancel_order(*order_id, symbol, *timestamp),
            StateMachineOperation::ExecuteTrade {
                trade_id,
                order_id,
                symbol,
                price,
                quantity,
                timestamp,
            } => self
                .apply_execute_trade(*trade_id, *order_id, symbol, *price, *quantity, *timestamp),
            StateMachineOperation::UpdateBalance {
                user_id,
                symbol,
                amount,
                timestamp,
            } => self.apply_update_balance(*user_id, symbol, *amount, *timestamp),
            StateMachineOperation::UpdateMarketData {
                symbol,
                bid_price,
                ask_price,
                volume,
                timestamp,
            } => self.apply_update_market_data(symbol, *bid_price, *ask_price, *volume, *timestamp),
            StateMachineOperation::Custom {
                operation_type,
                data,
                timestamp,
            } => self.apply_custom_operation(operation_type, data, *timestamp),
        }
    }

    /// 应用添加订单操作
    fn apply_add_order(
        &mut self,
        order_id: u64,
        symbol: &str,
        side: &str,
        price: u64,
        quantity: u64,
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let order_data = serde_json::json!({
            "order_id": order_id,
            "symbol": symbol,
            "side": side,
            "price": price,
            "quantity": quantity,
            "timestamp": timestamp,
            "status": "active"
        });

        let key = format!("order:{}:{}", symbol, order_id);
        state
            .data
            .insert(key, serde_json::to_vec(&order_data).unwrap());

        info!(
            "添加订单: order_id={}, symbol={}, side={}, price={}, quantity={}",
            order_id, symbol, side, price, quantity
        );
        Ok(())
    }

    /// 应用取消订单操作
    fn apply_cancel_order(
        &mut self,
        order_id: u64,
        symbol: &str,
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let key = format!("order:{}:{}", symbol, order_id);
        if let Some(order_data) = state.data.get(&key) {
            let mut order: serde_json::Value = serde_json::from_slice(order_data).unwrap();
            order["status"] = serde_json::Value::String("cancelled".to_string());
            order["cancelled_at"] = serde_json::Value::Number(timestamp.into());

            state.data.insert(key, serde_json::to_vec(&order).unwrap());
            info!("取消订单: order_id={}, symbol={}", order_id, symbol);
        } else {
            warn!("订单不存在: order_id={}, symbol={}", order_id, symbol);
        }

        Ok(())
    }

    /// 应用执行交易操作
    fn apply_execute_trade(
        &mut self,
        trade_id: u64,
        order_id: u64,
        symbol: &str,
        price: u64,
        quantity: u64,
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let trade_data = serde_json::json!({
            "trade_id": trade_id,
            "order_id": order_id,
            "symbol": symbol,
            "price": price,
            "quantity": quantity,
            "timestamp": timestamp
        });

        let key = format!("trade:{}:{}", symbol, trade_id);
        state
            .data
            .insert(key, serde_json::to_vec(&trade_data).unwrap());

        info!(
            "执行交易: trade_id={}, order_id={}, symbol={}, price={}, quantity={}",
            trade_id, order_id, symbol, price, quantity
        );
        Ok(())
    }

    /// 应用更新余额操作
    fn apply_update_balance(
        &mut self,
        user_id: u64,
        symbol: &str,
        amount: i64,
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let key = format!("balance:{}:{}", user_id, symbol);
        let current_balance = state
            .data
            .get(&key)
            .and_then(|data| serde_json::from_slice::<i64>(data).ok())
            .unwrap_or(0);

        let new_balance = current_balance + amount;
        state
            .data
            .insert(key, serde_json::to_vec(&new_balance).unwrap());

        info!(
            "更新余额: user_id={}, symbol={}, amount={}, new_balance={}",
            user_id, symbol, amount, new_balance
        );
        Ok(())
    }

    /// 应用更新市场数据操作
    fn apply_update_market_data(
        &mut self,
        symbol: &str,
        bid_price: u64,
        ask_price: u64,
        volume: u64,
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let market_data = serde_json::json!({
            "symbol": symbol,
            "bid_price": bid_price,
            "ask_price": ask_price,
            "volume": volume,
            "timestamp": timestamp
        });

        let key = format!("market_data:{}", symbol);
        state
            .data
            .insert(key, serde_json::to_vec(&market_data).unwrap());

        info!(
            "更新市场数据: symbol={}, bid_price={}, ask_price={}, volume={}",
            symbol, bid_price, ask_price, volume
        );
        Ok(())
    }

    /// 应用自定义操作
    fn apply_custom_operation(
        &mut self,
        operation_type: &str,
        data: &[u8],
        timestamp: u64,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();

        let key = format!("custom:{}:{}", operation_type, timestamp);
        state.data.insert(key, data.to_vec());

        info!(
            "应用自定义操作: type={}, data_size={}",
            operation_type,
            data.len()
        );
        Ok(())
    }

    /// 创建快照
    pub fn create_snapshot(&mut self, node: &RaftNode) -> Result<StateMachineSnapshot, String> {
        if !self.is_running {
            return Err("State machine is not running".to_string());
        }

        let start_time = std::time::Instant::now();
        let state = self.state.lock().unwrap();

        // 检查是否需要创建快照
        if state.last_applied_index < self.config.snapshot_interval {
            return Err("Not enough entries to create snapshot".to_string());
        }

        let snapshot_data = state.data.clone();
        let snapshot_size = snapshot_data.len();
        let snapshot_hash = self.calculate_state_hash(&snapshot_data);

        let mut snapshot = StateMachineSnapshot {
            version: state.version,
            snapshot_index: state.last_applied_index,
            snapshot_term: state.last_applied_term,
            data: snapshot_data,
            snapshot_hash,
            snapshot_size,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            compressed_data: None,
            encrypted_data: None,
        };

        // 压缩数据
        if self.config.enable_compression {
            snapshot.compressed_data = Some(self.compress_data(&snapshot.data)?);
        }

        // 加密数据
        if self.config.enable_encryption {
            if let Some(key) = &self.config.encryption_key {
                snapshot.encrypted_data = Some(self.encrypt_data(&snapshot.data, key)?);
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;

        // 更新统计信息
        self.stats.total_snapshots += 1;
        self.stats.successful_snapshots += 1;
        self.stats.last_snapshot_size = snapshot_size;

        if self.stats.min_snapshot_duration_ms == 0
            || duration < self.stats.min_snapshot_duration_ms
        {
            self.stats.min_snapshot_duration_ms = duration;
        }
        if duration > self.stats.max_snapshot_duration_ms {
            self.stats.max_snapshot_duration_ms = duration;
        }

        self.stats.avg_snapshot_duration_ms =
            (self.stats.avg_snapshot_duration_ms * (self.stats.total_snapshots - 1) + duration)
                / self.stats.total_snapshots;

        info!(
            "创建快照成功: version={}, index={}, size={}, duration={}ms",
            snapshot.version, snapshot.snapshot_index, snapshot_size, duration
        );

        Ok(snapshot)
    }

    /// 从快照恢复
    pub fn restore_from_snapshot(&mut self, snapshot: &StateMachineSnapshot) -> Result<(), String> {
        if !self.is_running {
            return Err("State machine is not running".to_string());
        }

        let start_time = std::time::Instant::now();

        // 解密数据
        let data = if let Some(encrypted_data) = &snapshot.encrypted_data {
            if let Some(key) = &self.config.encryption_key {
                self.decrypt_data(encrypted_data, key)?
            } else {
                return Err("Encryption key not provided".to_string());
            }
        } else {
            snapshot.data.clone()
        };

        // 解压数据
        let data = if let Some(compressed_data) = &snapshot.compressed_data {
            self.decompress_data(compressed_data)?
        } else {
            data
        };

        // 验证快照
        if self.config.enable_checksum {
            let calculated_hash = self.calculate_state_hash(&data);
            if calculated_hash != snapshot.snapshot_hash {
                return Err("Snapshot hash mismatch".to_string());
            }
        }

        // 恢复状态
        let mut state = self.state.lock().unwrap();
        state.version = snapshot.version;
        state.last_applied_index = snapshot.snapshot_index;
        state.last_applied_term = snapshot.snapshot_term;
        state.data = data;
        state.state_hash = snapshot.snapshot_hash.clone();
        state.last_updated = snapshot.created_at;

        let duration = start_time.elapsed().as_millis() as u64;

        info!(
            "从快照恢复成功: version={}, index={}, size={}, duration={}ms",
            snapshot.version, snapshot.snapshot_index, snapshot.snapshot_size, duration
        );

        Ok(())
    }

    /// 计算状态哈希
    fn calculate_state_hash(&self, data: &HashMap<String, Vec<u8>>) -> String {
        match self.config.checksum_algorithm {
            ChecksumAlgorithm::Sha256 => {
                use sha2::{Digest, Sha256};
                let mut hasher = Sha256::new();
                for (key, value) in data {
                    hasher.update(key.as_bytes());
                    hasher.update(value);
                }
                format!("{:x}", hasher.finalize())
            },
            ChecksumAlgorithm::Sha512 => {
                use sha2::{Digest, Sha512};
                let mut hasher = Sha512::new();
                for (key, value) in data {
                    hasher.update(key.as_bytes());
                    hasher.update(value);
                }
                format!("{:x}", hasher.finalize())
            },
            ChecksumAlgorithm::Blake3 => {
                use blake3::Hasher;
                let mut hasher = Hasher::new();
                for (key, value) in data {
                    hasher.update(key.as_bytes());
                    hasher.update(value);
                }
                hasher.finalize().to_hex().to_string()
            },
            ChecksumAlgorithm::Crc32 => {
                use crc32fast::Hasher;
                let mut hasher = Hasher::new();
                for (key, value) in data {
                    hasher.update(key.as_bytes());
                    hasher.update(value);
                }
                format!("{:x}", hasher.finalize())
            },
        }
    }

    /// 压缩数据
    fn compress_data(&self, data: &HashMap<String, Vec<u8>>) -> Result<Vec<u8>, String> {
        let serialized =
            serde_json::to_vec(data).map_err(|e| format!("Failed to serialize data: {}", e))?;

        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::Write;

        let mut encoder =
            GzEncoder::new(Vec::new(), Compression::new(self.config.compression_level));
        encoder
            .write_all(&serialized)
            .map_err(|e| format!("Failed to compress data: {}", e))?;
        encoder
            .finish()
            .map_err(|e| format!("Failed to finish compression: {}", e))
    }

    /// 解压数据
    fn decompress_data(&self, compressed_data: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
        use flate2::read::GzDecoder;
        use std::io::Read;

        let mut decoder = GzDecoder::new(compressed_data);
        let mut decompressed = Vec::new();
        decoder
            .read_to_end(&mut decompressed)
            .map_err(|e| format!("Failed to decompress data: {}", e))?;

        serde_json::from_slice(&decompressed)
            .map_err(|e| format!("Failed to deserialize data: {}", e))
    }

    /// 加密数据
    fn encrypt_data(&self, data: &HashMap<String, Vec<u8>>, key: &str) -> Result<Vec<u8>, String> {
        let serialized =
            serde_json::to_vec(data).map_err(|e| format!("Failed to serialize data: {}", e))?;

        use aes_gcm::aead::{Aead, KeyInit};
        use aes_gcm::{Aes256Gcm, Nonce};

        let key = aes_gcm::Key::<aes_gcm::Aes256Gcm>::from_slice(key.as_bytes());
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(b"unique nonce");

        cipher
            .encrypt(nonce, serialized.as_ref())
            .map_err(|e| format!("Failed to encrypt data: {}", e))
    }

    /// 解密数据
    fn decrypt_data(
        &self,
        encrypted_data: &[u8],
        key: &str,
    ) -> Result<HashMap<String, Vec<u8>>, String> {
        use aes_gcm::aead::{Aead, KeyInit};
        use aes_gcm::{Aes256Gcm, Nonce};

        let key = aes_gcm::Key::<aes_gcm::Aes256Gcm>::from_slice(key.as_bytes());
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(b"unique nonce");

        let decrypted = cipher
            .decrypt(nonce, encrypted_data)
            .map_err(|e| format!("Failed to decrypt data: {}", e))?;
        serde_json::from_slice(&decrypted).map_err(|e| format!("Failed to deserialize data: {}", e))
    }

    /// 获取当前状态
    pub fn get_current_state(&self) -> StateMachineState {
        self.state.lock().unwrap().clone()
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> StateMachineStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止状态机
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("State machine is not running".to_string());
        }

        self.is_running = false;
        info!("状态机已停止: type={:?}", self.config.state_machine_type);
        Ok(())
    }
}

/// 状态机构建器
pub struct StateMachineBuilder {
    config: StateMachineConfig,
}

impl StateMachineBuilder {
    pub fn new() -> Self {
        Self {
            config: StateMachineConfig::default(),
        }
    }

    pub fn state_machine_type(mut self, state_machine_type: StateMachineType) -> Self {
        self.config.state_machine_type = state_machine_type;
        self
    }

    pub fn snapshot_interval(mut self, interval: u64) -> Self {
        self.config.snapshot_interval = interval;
        self
    }

    pub fn snapshot_threshold(mut self, threshold: usize) -> Self {
        self.config.snapshot_threshold = threshold;
        self
    }

    pub fn enable_compression(mut self, enabled: bool) -> Self {
        self.config.enable_compression = enabled;
        self
    }

    pub fn compression_level(mut self, level: u32) -> Self {
        self.config.compression_level = level;
        self
    }

    pub fn enable_encryption(mut self, enabled: bool) -> Self {
        self.config.enable_encryption = enabled;
        self
    }

    pub fn encryption_key(mut self, key: String) -> Self {
        self.config.encryption_key = Some(key);
        self
    }

    pub fn enable_checksum(mut self, enabled: bool) -> Self {
        self.config.enable_checksum = enabled;
        self
    }

    pub fn checksum_algorithm(mut self, algorithm: ChecksumAlgorithm) -> Self {
        self.config.checksum_algorithm = algorithm;
        self
    }

    pub fn build(self) -> StateMachine {
        StateMachine::new(self.config)
    }
}

impl Default for StateMachineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::raft_consensus::{RaftConfig, RaftNode};
    use super::*;

    #[test]
    fn test_state_machine_creation() {
        let state_machine = StateMachineBuilder::new()
            .state_machine_type(StateMachineType::OrderBook)
            .snapshot_interval(1000)
            .enable_compression(true)
            .build();

        assert!(!state_machine.is_running());
        assert_eq!(state_machine.get_stats().total_operations, 0);
    }

    #[test]
    fn test_state_machine_operations() {
        let mut state_machine = StateMachineBuilder::new()
            .state_machine_type(StateMachineType::OrderBook)
            .build();

        state_machine.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        // 测试添加订单操作
        let operation = StateMachineOperation::AddOrder {
            order_id: 1,
            symbol: "BTC/USDT".to_string(),
            side: "buy".to_string(),
            price: 50000,
            quantity: 100,
            timestamp: 1234567890,
        };

        let entry = LogEntry {
            index: 1,
            term: 1,
            data: serde_json::to_vec(&operation).unwrap(),
            timestamp: 1234567890,
        };

        let result = state_machine.apply_log_entry(&mut node, &entry);
        assert!(result.is_ok());

        let stats = state_machine.get_stats();
        assert_eq!(stats.total_operations, 1);
        assert_eq!(stats.successful_operations, 1);

        state_machine.stop().unwrap();
    }

    #[test]
    fn test_state_machine_snapshot() {
        let mut state_machine = StateMachineBuilder::new()
            .state_machine_type(StateMachineType::OrderBook)
            .snapshot_interval(1)
            .build();

        state_machine.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        // 添加一些操作
        let operation = StateMachineOperation::AddOrder {
            order_id: 1,
            symbol: "BTC/USDT".to_string(),
            side: "buy".to_string(),
            price: 50000,
            quantity: 100,
            timestamp: 1234567890,
        };

        let entry = LogEntry {
            index: 1,
            term: 1,
            data: serde_json::to_vec(&operation).unwrap(),
            timestamp: 1234567890,
        };

        state_machine.apply_log_entry(&mut node, &entry).unwrap();

        // 创建快照
        let snapshot = state_machine.create_snapshot(&node);
        assert!(snapshot.is_ok());

        let snapshot = snapshot.unwrap();
        assert_eq!(snapshot.version, 1);
        assert_eq!(snapshot.snapshot_index, 1);
        assert!(snapshot.snapshot_size > 0);

        let stats = state_machine.get_stats();
        assert_eq!(stats.total_snapshots, 1);
        assert_eq!(stats.successful_snapshots, 1);

        state_machine.stop().unwrap();
    }

    #[test]
    fn test_state_machine_restore() {
        let mut state_machine = StateMachineBuilder::new()
            .state_machine_type(StateMachineType::OrderBook)
            .build();

        state_machine.start().unwrap();

        let mut node = RaftNode::new(RaftConfig {
            node_id: 1,
            cluster_id: 1,
            ..Default::default()
        });

        // 创建快照
        let snapshot = StateMachineSnapshot {
            version: 1,
            snapshot_index: 1,
            snapshot_term: 1,
            data: HashMap::new(),
            snapshot_hash: "test_hash".to_string(),
            snapshot_size: 0,
            created_at: 1234567890,
            compressed_data: None,
            encrypted_data: None,
        };

        let result = state_machine.restore_from_snapshot(&snapshot);
        assert!(result.is_ok());

        let state = state_machine.get_current_state();
        assert_eq!(state.version, 1);
        assert_eq!(state.last_applied_index, 1);

        state_machine.stop().unwrap();
    }
}
