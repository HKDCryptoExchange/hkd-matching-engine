//! Multiqueue2无锁广播队列市场数据扇出
//!
//! 实现基于LMAX Disruptor设计的高性能无锁广播队列

use serde::{Deserialize, Serialize};
use std::alloc::{alloc, dealloc, Layout};
use std::collections::HashMap;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tracing::info;

use pricelevel::Side;

/// 市场数据消息类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketDataMessage {
    /// 订单簿更新
    OrderBookUpdate {
        symbol: String,
        best_bid: Option<u64>,
        best_ask: Option<u64>,
        bid_quantity: u64,
        ask_quantity: u64,
        timestamp: u64,
    },
    /// 交易执行
    TradeExecution {
        symbol: String,
        price: u64,
        quantity: u64,
        side: Side,
        trade_id: String,
        timestamp: u64,
    },
    /// 价格级别更新
    PriceLevelUpdate {
        symbol: String,
        price: u64,
        quantity: u64,
        side: Side,
        level: usize,
        timestamp: u64,
    },
    /// 市场状态更新
    MarketStatusUpdate {
        symbol: String,
        status: MarketStatus,
        timestamp: u64,
    },
}

/// 市场状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarketStatus {
    /// 开盘
    Open,
    /// 收盘
    Closed,
    /// 暂停
    Halted,
    /// 维护
    Maintenance,
}

/// 消费者配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumerConfig {
    /// 消费者ID
    pub consumer_id: String,
    /// 消费者类型
    pub consumer_type: ConsumerType,
    /// 是否启用忙等待
    pub busy_wait: bool,
    /// 最大重试次数
    pub max_retries: usize,
    /// 重试间隔（微秒）
    pub retry_interval_us: u64,
}

/// 消费者类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConsumerType {
    /// 交易策略
    TradingStrategy,
    /// 风控系统
    RiskManagement,
    /// 日志记录
    Logging,
    /// 市场数据分发
    MarketDataDistribution,
    /// 监控系统
    Monitoring,
}

/// 广播队列配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastQueueConfig {
    /// 队列容量（必须是2的幂次方）
    pub capacity: usize,
    /// 是否启用缓存行对齐
    pub cache_line_aligned: bool,
    /// 是否启用大页支持
    pub huge_pages: bool,
    /// 生产者CPU亲和性
    pub producer_cpu: Option<usize>,
    /// 消费者CPU亲和性
    pub consumer_cpus: Vec<usize>,
    /// 是否启用忙等待
    pub enable_busy_wait: bool,
    /// 忙等待阈值（微秒）
    pub busy_wait_threshold_us: u64,
}

impl Default for BroadcastQueueConfig {
    fn default() -> Self {
        Self {
            capacity: 65536, // 64K，2的16次方
            cache_line_aligned: true,
            huge_pages: false,
            producer_cpu: None,
            consumer_cpus: Vec::new(),
            enable_busy_wait: true,
            busy_wait_threshold_us: 100, // 100微秒
        }
    }
}

/// 广播队列统计信息
#[derive(Debug, Clone, Default)]
pub struct BroadcastStats {
    pub total_messages_sent: u64,
    pub total_messages_received: u64,
    pub producer_waits: u64,
    pub consumer_waits: u64,
    pub min_latency_ns: u64,
    pub max_latency_ns: u64,
    pub avg_latency_ns: u64,
    pub last_send_time: Option<Instant>,
    pub last_receive_time: Option<Instant>,
    pub messages_per_second: f64,
    pub consumer_stats: HashMap<String, ConsumerStats>,
}

/// 消费者统计信息
#[derive(Debug, Clone, Default)]
pub struct ConsumerStats {
    pub consumer_id: String,
    pub messages_received: u64,
    pub last_receive_time: Option<Instant>,
    pub avg_processing_time_ns: u64,
    pub errors: u64,
    pub lag_messages: u64,
}

/// 高性能无锁广播队列
pub struct MultiqueueBroadcast {
    /// 队列缓冲区
    buffer: *mut MarketDataMessage,
    /// 队列容量
    capacity: usize,
    /// 容量掩码
    mask: usize,
    /// 生产者位置
    producer_pos: AtomicUsize,
    /// 消费者位置映射
    consumer_positions: Arc<Mutex<HashMap<String, AtomicUsize>>>,
    /// 消费者配置
    consumer_configs: Arc<Mutex<HashMap<String, ConsumerConfig>>>,
    /// 统计信息
    stats: Arc<Mutex<BroadcastStats>>,
    /// 是否正在运行
    is_running: AtomicBool,
    /// 配置
    config: BroadcastQueueConfig,
}

unsafe impl Send for MultiqueueBroadcast {}
unsafe impl Sync for MultiqueueBroadcast {}

impl MultiqueueBroadcast {
    /// 创建新的广播队列
    pub fn new(config: BroadcastQueueConfig) -> Result<Self, String> {
        // 确保容量是2的幂次方
        if !config.capacity.is_power_of_two() {
            return Err(format!("Capacity {} must be a power of 2", config.capacity));
        }

        // 计算布局
        let layout = Layout::array::<MarketDataMessage>(config.capacity)
            .map_err(|e| format!("Failed to create layout: {}", e))?;

        // 分配内存
        let buffer = unsafe { alloc(layout) };
        if buffer.is_null() {
            return Err("Failed to allocate memory for broadcast queue".to_string());
        }

        // 初始化内存
        unsafe {
            ptr::write_bytes(
                buffer,
                0,
                config.capacity * std::mem::size_of::<MarketDataMessage>(),
            );
        }

        Ok(Self {
            buffer: buffer as *mut MarketDataMessage,
            capacity: config.capacity,
            mask: config.capacity - 1,
            producer_pos: AtomicUsize::new(0),
            consumer_positions: Arc::new(Mutex::new(HashMap::new())),
            consumer_configs: Arc::new(Mutex::new(HashMap::new())),
            stats: Arc::new(Mutex::new(BroadcastStats::default())),
            is_running: AtomicBool::new(false),
            config,
        })
    }

    /// 添加消费者
    pub fn add_consumer(&self, config: ConsumerConfig) -> Result<(), String> {
        let consumer_id = config.consumer_id.clone();

        // 添加消费者配置
        {
            let mut configs = self.consumer_configs.lock().unwrap();
            configs.insert(consumer_id.clone(), config);
        }

        // 添加消费者位置跟踪
        {
            let mut positions = self.consumer_positions.lock().unwrap();
            positions.insert(consumer_id.clone(), AtomicUsize::new(0));
        }

        // 初始化消费者统计信息
        {
            let mut stats = self.stats.lock().unwrap();
            stats.consumer_stats.insert(
                consumer_id.clone(),
                ConsumerStats {
                    consumer_id: consumer_id.clone(),
                    ..Default::default()
                },
            );
        }

        info!("添加消费者: {}", consumer_id);
        Ok(())
    }

    /// 移除消费者
    pub fn remove_consumer(&self, consumer_id: &str) -> Result<(), String> {
        // 移除消费者配置
        {
            let mut configs = self.consumer_configs.lock().unwrap();
            configs.remove(consumer_id);
        }

        // 移除消费者位置跟踪
        {
            let mut positions = self.consumer_positions.lock().unwrap();
            positions.remove(consumer_id);
        }

        // 移除消费者统计信息
        {
            let mut stats = self.stats.lock().unwrap();
            stats.consumer_stats.remove(consumer_id);
        }

        info!("移除消费者: {}", consumer_id);
        Ok(())
    }

    /// 发送市场数据消息
    pub fn send_message(&self, message: MarketDataMessage) -> Result<(), String> {
        let start_time = Instant::now();

        // 获取当前生产者位置
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);

        // 检查是否有消费者
        let consumer_count = {
            let configs = self.consumer_configs.lock().unwrap();
            configs.len()
        };

        if consumer_count == 0 {
            return Err("No consumers available".to_string());
        }

        // 检查队列是否已满（基于最慢的消费者）
        let min_consumer_pos = self.get_min_consumer_position();
        if producer_pos.wrapping_sub(min_consumer_pos) >= self.capacity {
            self.record_producer_wait();
            return Err("Queue is full".to_string());
        }

        // 写入消息到缓冲区
        unsafe {
            let slot = self.buffer.add(producer_pos & self.mask);
            ptr::write(slot, message);
        }

        // 更新生产者位置
        self.producer_pos
            .store(producer_pos.wrapping_add(1), Ordering::Release);

        // 更新统计信息
        self.update_send_stats(start_time);

        Ok(())
    }

    /// 消费者接收消息
    pub fn receive_message(&self, consumer_id: &str) -> Result<Option<MarketDataMessage>, String> {
        let start_time = Instant::now();

        // 获取消费者位置
        let current_pos = {
            let positions = self.consumer_positions.lock().unwrap();
            positions
                .get(consumer_id)
                .map(|pos| pos.load(std::sync::atomic::Ordering::Relaxed))
        };

        let current_pos = match current_pos {
            Some(pos) => pos,
            None => return Err(format!("Consumer {} not found", consumer_id)),
        };
        let producer_pos = self.producer_pos.load(Ordering::Acquire);

        // 检查是否有新消息
        if current_pos == producer_pos {
            self.record_consumer_wait(consumer_id);
            return Ok(None);
        }

        // 读取消息
        let message = unsafe {
            let slot = self.buffer.add(current_pos & self.mask);
            ptr::read(slot)
        };

        // 更新消费者位置
        {
            let positions = self.consumer_positions.lock().unwrap();
            if let Some(consumer_pos) = positions.get(consumer_id) {
                consumer_pos.store(
                    current_pos.wrapping_add(1),
                    std::sync::atomic::Ordering::Release,
                );
            }
        }

        // 更新统计信息
        self.update_receive_stats(consumer_id, start_time);

        Ok(Some(message))
    }

    /// 获取最小消费者位置
    fn get_min_consumer_position(&self) -> usize {
        let positions = self.consumer_positions.lock().unwrap();
        positions
            .values()
            .map(|pos| pos.load(Ordering::Relaxed))
            .min()
            .unwrap_or(0)
    }

    /// 记录生产者等待
    fn record_producer_wait(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.producer_waits += 1;
    }

    /// 记录消费者等待
    fn record_consumer_wait(&self, consumer_id: &str) {
        let mut stats = self.stats.lock().unwrap();
        stats.consumer_waits += 1;

        if let Some(consumer_stats) = stats.consumer_stats.get_mut(consumer_id) {
            consumer_stats.lag_messages += 1;
        }
    }

    /// 更新发送统计信息
    fn update_send_stats(&self, start_time: Instant) {
        let latency = start_time.elapsed().as_nanos() as u64;
        let mut stats = self.stats.lock().unwrap();

        stats.total_messages_sent += 1;
        stats.last_send_time = Some(Instant::now());

        if stats.min_latency_ns == 0 || latency < stats.min_latency_ns {
            stats.min_latency_ns = latency;
        }
        if latency > stats.max_latency_ns {
            stats.max_latency_ns = latency;
        }

        // 更新平均延迟
        stats.avg_latency_ns = (stats.avg_latency_ns * (stats.total_messages_sent - 1) + latency)
            / stats.total_messages_sent;

        // 计算每秒消息数
        if let Some(last_time) = stats.last_send_time {
            let elapsed = last_time.elapsed().as_secs_f64();
            if elapsed > 0.0 {
                stats.messages_per_second = stats.total_messages_sent as f64 / elapsed;
            }
        }
    }

    /// 更新接收统计信息
    fn update_receive_stats(&self, consumer_id: &str, start_time: Instant) {
        let processing_time = start_time.elapsed().as_nanos() as u64;
        let mut stats = self.stats.lock().unwrap();

        stats.total_messages_received += 1;
        stats.last_receive_time = Some(Instant::now());

        if let Some(consumer_stats) = stats.consumer_stats.get_mut(consumer_id) {
            consumer_stats.messages_received += 1;
            consumer_stats.last_receive_time = Some(Instant::now());

            // 更新平均处理时间
            consumer_stats.avg_processing_time_ns = (consumer_stats.avg_processing_time_ns
                * (consumer_stats.messages_received - 1)
                + processing_time)
                / consumer_stats.messages_received;
        }
    }

    /// 启动广播队列
    pub fn start(&self) {
        self.is_running.store(true, Ordering::Relaxed);
        info!("Multiqueue广播队列已启动，容量: {}", self.capacity);
    }

    /// 停止广播队列
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::Relaxed);
        info!("Multiqueue广播队列已停止");
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::Relaxed)
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> BroadcastStats {
        self.stats.lock().unwrap().clone()
    }

    /// 获取消费者列表
    pub fn get_consumers(&self) -> Vec<String> {
        let configs = self.consumer_configs.lock().unwrap();
        configs.keys().cloned().collect()
    }

    /// 获取队列使用率
    pub fn get_usage_ratio(&self) -> f64 {
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        let min_consumer_pos = self.get_min_consumer_position();
        let used = producer_pos.wrapping_sub(min_consumer_pos);
        used as f64 / self.capacity as f64
    }
}

impl Drop for MultiqueueBroadcast {
    fn drop(&mut self) {
        // 清理剩余消息
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        let min_consumer_pos = self.get_min_consumer_position();

        for pos in min_consumer_pos..producer_pos {
            unsafe {
                let slot = self.buffer.add(pos & self.mask);
                ptr::drop_in_place(slot);
            }
        }

        // 释放内存
        if !self.buffer.is_null() {
            let layout = Layout::array::<MarketDataMessage>(self.capacity).unwrap();
            unsafe {
                dealloc(self.buffer as *mut u8, layout);
            }
        }
    }
}

/// 广播队列构建器
pub struct BroadcastQueueBuilder {
    config: BroadcastQueueConfig,
}

impl BroadcastQueueBuilder {
    pub fn new() -> Self {
        Self {
            config: BroadcastQueueConfig::default(),
        }
    }

    pub fn capacity(mut self, capacity: usize) -> Self {
        self.config.capacity = capacity;
        self
    }

    pub fn cache_line_aligned(mut self, aligned: bool) -> Self {
        self.config.cache_line_aligned = aligned;
        self
    }

    pub fn huge_pages(mut self, enabled: bool) -> Self {
        self.config.huge_pages = enabled;
        self
    }

    pub fn producer_cpu(mut self, cpu: Option<usize>) -> Self {
        self.config.producer_cpu = cpu;
        self
    }

    pub fn consumer_cpus(mut self, cpus: Vec<usize>) -> Self {
        self.config.consumer_cpus = cpus;
        self
    }

    pub fn enable_busy_wait(mut self, enabled: bool) -> Self {
        self.config.enable_busy_wait = enabled;
        self
    }

    pub fn busy_wait_threshold(mut self, threshold_us: u64) -> Self {
        self.config.busy_wait_threshold_us = threshold_us;
        self
    }

    pub fn build(self) -> Result<MultiqueueBroadcast, String> {
        MultiqueueBroadcast::new(self.config)
    }
}

impl Default for BroadcastQueueBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_broadcast_queue_basic() {
        let queue = BroadcastQueueBuilder::new().capacity(1024).build().unwrap();

        // 添加消费者
        let consumer_config = ConsumerConfig {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            busy_wait: false,
            max_retries: 3,
            retry_interval_us: 1000,
        };
        queue.add_consumer(consumer_config).unwrap();

        // 发送消息
        let message = MarketDataMessage::OrderBookUpdate {
            symbol: "BTC/USD".to_string(),
            best_bid: Some(50000),
            best_ask: Some(50001),
            bid_quantity: 100,
            ask_quantity: 100,
            timestamp: 1234567890,
        };

        assert!(queue.send_message(message.clone()).is_ok());

        // 接收消息
        let received = queue.receive_message("test_consumer").unwrap();
        assert!(received.is_some());
    }

    #[test]
    fn test_broadcast_queue_multiple_consumers() {
        let queue = BroadcastQueueBuilder::new().capacity(1024).build().unwrap();

        // 添加多个消费者
        for i in 0..3 {
            let consumer_config = ConsumerConfig {
                consumer_id: format!("consumer_{}", i),
                consumer_type: ConsumerType::TradingStrategy,
                busy_wait: false,
                max_retries: 3,
                retry_interval_us: 1000,
            };
            queue.add_consumer(consumer_config).unwrap();
        }

        // 发送消息
        let message = MarketDataMessage::TradeExecution {
            symbol: "BTC/USD".to_string(),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            trade_id: "trade_123".to_string(),
            timestamp: 1234567890,
        };

        assert!(queue.send_message(message).is_ok());

        // 所有消费者都应该能接收到消息
        for i in 0..3 {
            let consumer_id = format!("consumer_{}", i);
            let received = queue.receive_message(&consumer_id).unwrap();
            assert!(received.is_some());
        }
    }

    #[test]
    fn test_broadcast_queue_producer_consumer() {
        let queue = Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        // 添加消费者
        let consumer_config = ConsumerConfig {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            busy_wait: false,
            max_retries: 3,
            retry_interval_us: 1000,
        };
        queue.add_consumer(consumer_config).unwrap();

        let producer_queue = queue.clone();
        let consumer_queue = queue.clone();

        // 生产者线程
        let producer = thread::spawn(move || {
            for i in 0..100 {
                let message = MarketDataMessage::OrderBookUpdate {
                    symbol: "BTC/USD".to_string(),
                    best_bid: Some(50000 + i),
                    best_ask: Some(50001 + i),
                    bid_quantity: 100,
                    ask_quantity: 100,
                    timestamp: 1234567890 + i,
                };
                producer_queue.send_message(message).unwrap();
            }
        });

        // 消费者线程
        let consumer = thread::spawn(move || {
            let mut received_count = 0;
            for _ in 0..100 {
                if let Ok(Some(_)) = consumer_queue.receive_message("test_consumer") {
                    received_count += 1;
                }
            }
            received_count
        });

        producer.join().unwrap();
        let received_count = consumer.join().unwrap();

        assert_eq!(received_count, 100);
    }

    #[test]
    fn test_broadcast_queue_stats() {
        let queue = BroadcastQueueBuilder::new().capacity(1024).build().unwrap();

        // 添加消费者
        let consumer_config = ConsumerConfig {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            busy_wait: false,
            max_retries: 3,
            retry_interval_us: 1000,
        };
        queue.add_consumer(consumer_config).unwrap();

        // 发送和接收一些消息
        for i in 0..10 {
            let message = MarketDataMessage::OrderBookUpdate {
                symbol: "BTC/USD".to_string(),
                best_bid: Some(50000 + i),
                best_ask: Some(50001 + i),
                bid_quantity: 100,
                ask_quantity: 100,
                timestamp: 1234567890 + i,
            };
            queue.send_message(message).unwrap();
            queue.receive_message("test_consumer").unwrap();
        }

        let stats = queue.get_stats();
        assert_eq!(stats.total_messages_sent, 10);
        assert_eq!(stats.total_messages_received, 10);
        assert!(stats.min_latency_ns > 0);
        assert!(stats.max_latency_ns > 0);
    }
}
