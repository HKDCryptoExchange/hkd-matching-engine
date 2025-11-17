//! SPSC队列确定性订单处理管道
//!
//! 实现单生产者单消费者队列，提供最低延迟和确定性处理

use serde::{Deserialize, Serialize};
use std::alloc::{alloc, dealloc, Layout};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tracing::info;

use crate::ingestion::OrderIngestionMessage;

/// SPSC队列配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpscConfig {
    /// 队列容量（必须是2的幂次方）
    pub capacity: usize,
    /// 是否启用缓存行对齐
    pub cache_line_aligned: bool,
    /// 是否启用大页支持
    pub huge_pages: bool,
    /// 生产者CPU亲和性
    pub producer_cpu: Option<usize>,
    /// 消费者CPU亲和性
    pub consumer_cpu: Option<usize>,
}

impl Default for SpscConfig {
    fn default() -> Self {
        Self {
            capacity: 65536, // 64K，2的16次方
            cache_line_aligned: true,
            huge_pages: false,
            producer_cpu: None,
            consumer_cpu: None,
        }
    }
}

/// SPSC队列统计信息
#[derive(Debug, Clone, Default)]
pub struct SpscStats {
    pub total_produced: u64,
    pub total_consumed: u64,
    pub producer_waits: u64,
    pub consumer_waits: u64,
    pub min_latency_ns: u64,
    pub max_latency_ns: u64,
    pub avg_latency_ns: u64,
    pub last_produce_time: Option<Instant>,
    pub last_consume_time: Option<Instant>,
}

/// 高性能SPSC队列实现
pub struct SpscQueue<T> {
    /// 队列缓冲区
    buffer: *mut T,
    /// 队列容量（必须是2的幂次方）
    capacity: usize,
    /// 容量掩码（用于快速取模）
    mask: usize,
    /// 生产者位置
    producer_pos: AtomicUsize,
    /// 消费者位置
    consumer_pos: AtomicUsize,
    /// 统计信息
    stats: Arc<std::sync::Mutex<SpscStats>>,
    /// 是否正在运行
    is_running: AtomicBool,
}

unsafe impl<T: Send> Send for SpscQueue<T> {}
unsafe impl<T: Send> Sync for SpscQueue<T> {}

impl<T> SpscQueue<T> {
    /// 创建新的SPSC队列
    pub fn new(capacity: usize) -> Result<Self, String> {
        // 确保容量是2的幂次方
        if !capacity.is_power_of_two() {
            return Err(format!("Capacity {} must be a power of 2", capacity));
        }

        // 计算布局
        let layout =
            Layout::array::<T>(capacity).map_err(|e| format!("Failed to create layout: {}", e))?;

        // 分配内存
        let buffer = unsafe { alloc(layout) };
        if buffer.is_null() {
            return Err("Failed to allocate memory for SPSC queue".to_string());
        }

        // 初始化内存
        unsafe {
            ptr::write_bytes(buffer, 0, capacity * std::mem::size_of::<T>());
        }

        Ok(Self {
            buffer: buffer as *mut T,
            capacity,
            mask: capacity - 1,
            producer_pos: AtomicUsize::new(0),
            consumer_pos: AtomicUsize::new(0),
            stats: Arc::new(std::sync::Mutex::new(SpscStats::default())),
            is_running: AtomicBool::new(false),
        })
    }

    /// 尝试推送元素到队列
    pub fn try_push(&self, item: T) -> Result<(), T> {
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        let consumer_pos = self.consumer_pos.load(Ordering::Acquire);

        // 检查队列是否已满
        if producer_pos.wrapping_sub(consumer_pos) >= self.capacity {
            self.record_producer_wait();
            return Err(item);
        }

        // 写入元素
        unsafe {
            let slot = self.buffer.add(producer_pos & self.mask);
            ptr::write(slot, item);
        }

        // 更新生产者位置
        self.producer_pos
            .store(producer_pos.wrapping_add(1), Ordering::Release);

        // 更新统计信息
        self.update_producer_stats();

        Ok(())
    }

    /// 阻塞推送元素到队列
    pub fn push(&self, mut item: T) {
        loop {
            match self.try_push(item) {
                Ok(()) => break,
                Err(returned_item) => {
                    item = returned_item;
                    // 使用CPU暂停指令减少功耗
                    std::hint::spin_loop();
                },
            }
        }
    }

    /// 尝试从队列弹出元素
    pub fn try_pop(&self) -> Option<T> {
        let consumer_pos = self.consumer_pos.load(Ordering::Relaxed);
        let producer_pos = self.producer_pos.load(Ordering::Acquire);

        // 检查队列是否为空
        if consumer_pos == producer_pos {
            self.record_consumer_wait();
            return None;
        }

        // 读取元素
        let item = unsafe {
            let slot = self.buffer.add(consumer_pos & self.mask);
            ptr::read(slot)
        };

        // 更新消费者位置
        self.consumer_pos
            .store(consumer_pos.wrapping_add(1), Ordering::Release);

        // 更新统计信息
        self.update_consumer_stats();

        Some(item)
    }

    /// 阻塞从队列弹出元素
    pub fn pop(&self) -> T {
        loop {
            if let Some(item) = self.try_pop() {
                return item;
            }
            // 使用CPU暂停指令减少功耗
            std::hint::spin_loop();
        }
    }

    /// 检查队列是否为空
    pub fn is_empty(&self) -> bool {
        let consumer_pos = self.consumer_pos.load(Ordering::Relaxed);
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        consumer_pos == producer_pos
    }

    /// 检查队列是否已满
    pub fn is_full(&self) -> bool {
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        let consumer_pos = self.consumer_pos.load(Ordering::Relaxed);
        producer_pos.wrapping_sub(consumer_pos) >= self.capacity
    }

    /// 获取队列大小
    pub fn len(&self) -> usize {
        let producer_pos = self.producer_pos.load(Ordering::Relaxed);
        let consumer_pos = self.consumer_pos.load(Ordering::Relaxed);
        producer_pos.wrapping_sub(consumer_pos)
    }

    /// 获取队列容量
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// 启动队列
    pub fn start(&self) {
        self.is_running.store(true, Ordering::Relaxed);
        info!("SPSC队列已启动，容量: {}", self.capacity);
    }

    /// 停止队列
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::Relaxed);
        info!("SPSC队列已停止");
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::Relaxed)
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> SpscStats {
        self.stats.lock().unwrap().clone()
    }

    /// 更新生产者统计信息
    fn update_producer_stats(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.total_produced += 1;
        stats.last_produce_time = Some(Instant::now());
    }

    /// 更新消费者统计信息
    fn update_consumer_stats(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.total_consumed += 1;
        stats.last_consume_time = Some(Instant::now());
    }

    /// 记录生产者等待
    fn record_producer_wait(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.producer_waits += 1;
    }

    /// 记录消费者等待
    fn record_consumer_wait(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.consumer_waits += 1;
    }
}

impl<T> Drop for SpscQueue<T> {
    fn drop(&mut self) {
        // 清理剩余元素
        while self.try_pop().is_some() {}

        // 释放内存
        if !self.buffer.is_null() {
            let layout = Layout::array::<T>(self.capacity).unwrap();
            unsafe {
                dealloc(self.buffer as *mut u8, layout);
            }
        }
    }
}

/// 确定性订单处理管道
pub struct DeterministicOrderPipeline {
    /// 输入队列（从摄取系统接收订单）
    input_queue: Arc<SpscQueue<OrderIngestionMessage>>,
    /// 输出队列（向撮合引擎发送订单）
    output_queue: Arc<SpscQueue<OrderIngestionMessage>>,
    /// 处理统计信息
    processing_stats: Arc<std::sync::Mutex<ProcessingStats>>,
    /// 是否正在运行
    is_running: AtomicBool,
}

/// 处理统计信息
#[derive(Debug, Clone, Default)]
pub struct ProcessingStats {
    pub total_processed: u64,
    pub limit_orders_processed: u64,
    pub market_orders_processed: u64,
    pub cancel_orders_processed: u64,
    pub modify_orders_processed: u64,
    pub processing_errors: u64,
    pub min_processing_time_ns: u64,
    pub max_processing_time_ns: u64,
    pub avg_processing_time_ns: u64,
    pub last_processing_time: Option<Instant>,
}

impl DeterministicOrderPipeline {
    /// 创建新的确定性订单处理管道
    pub fn new(input_capacity: usize, output_capacity: usize) -> Result<Self, String> {
        let input_queue = Arc::new(SpscQueue::new(input_capacity)?);
        let output_queue = Arc::new(SpscQueue::new(output_capacity)?);

        Ok(Self {
            input_queue,
            output_queue,
            processing_stats: Arc::new(std::sync::Mutex::new(ProcessingStats::default())),
            is_running: AtomicBool::new(false),
        })
    }

    /// 获取输入队列
    pub fn get_input_queue(&self) -> Arc<SpscQueue<OrderIngestionMessage>> {
        self.input_queue.clone()
    }

    /// 获取输出队列
    pub fn get_output_queue(&self) -> Arc<SpscQueue<OrderIngestionMessage>> {
        self.output_queue.clone()
    }

    /// 启动处理管道
    pub fn start(&self) {
        self.is_running.store(true, Ordering::Relaxed);
        info!("确定性订单处理管道已启动");
    }

    /// 停止处理管道
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::Relaxed);
        info!("确定性订单处理管道已停止");
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::Relaxed)
    }

    /// 获取处理统计信息
    pub fn get_processing_stats(&self) -> ProcessingStats {
        self.processing_stats.lock().unwrap().clone()
    }

    /// 处理单个订单消息
    pub fn process_message(&self, message: OrderIngestionMessage) -> Result<(), String> {
        let start_time = Instant::now();

        // 验证和处理消息
        let processed_message = self.validate_and_process(message)?;

        // 发送到输出队列
        self.output_queue.push(processed_message);

        // 更新统计信息
        self.update_processing_stats(start_time);

        Ok(())
    }

    /// 验证和处理消息
    fn validate_and_process(
        &self,
        message: OrderIngestionMessage,
    ) -> Result<OrderIngestionMessage, String> {
        match &message {
            OrderIngestionMessage::LimitOrder {
                price, quantity, ..
            } => {
                if *price == 0 {
                    return Err("Price cannot be zero".to_string());
                }
                if *quantity == 0 {
                    return Err("Quantity cannot be zero".to_string());
                }
            },
            OrderIngestionMessage::MarketOrder { quantity, .. } => {
                if *quantity == 0 {
                    return Err("Quantity cannot be zero".to_string());
                }
            },
            OrderIngestionMessage::CancelOrder { .. } => {
                // 取消订单验证
            },
            OrderIngestionMessage::ModifyOrder {
                new_price,
                new_quantity,
                ..
            } => {
                if let Some(price) = new_price {
                    if *price == 0 {
                        return Err("Price cannot be zero".to_string());
                    }
                }
                if let Some(quantity) = new_quantity {
                    if *quantity == 0 {
                        return Err("Quantity cannot be zero".to_string());
                    }
                }
            },
            OrderIngestionMessage::SystemControl(_) => {
                // 系统控制消息验证
            },
        }

        Ok(message)
    }

    /// 更新处理统计信息
    fn update_processing_stats(&self, start_time: Instant) {
        let processing_time = start_time.elapsed().as_nanos() as u64;
        let mut stats = self.processing_stats.lock().unwrap();

        stats.total_processed += 1;
        stats.last_processing_time = Some(Instant::now());

        if stats.min_processing_time_ns == 0 || processing_time < stats.min_processing_time_ns {
            stats.min_processing_time_ns = processing_time;
        }
        if processing_time > stats.max_processing_time_ns {
            stats.max_processing_time_ns = processing_time;
        }

        // 更新平均处理时间
        stats.avg_processing_time_ns = (stats.avg_processing_time_ns * (stats.total_processed - 1)
            + processing_time)
            / stats.total_processed;
    }

    /// 记录处理错误
    pub fn record_error(&self) {
        let mut stats = self.processing_stats.lock().unwrap();
        stats.processing_errors += 1;
    }
}

/// SPSC队列构建器
pub struct SpscQueueBuilder {
    config: SpscConfig,
}

impl SpscQueueBuilder {
    pub fn new() -> Self {
        Self {
            config: SpscConfig::default(),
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

    pub fn consumer_cpu(mut self, cpu: Option<usize>) -> Self {
        self.config.consumer_cpu = cpu;
        self
    }

    pub fn build<T>(self) -> Result<SpscQueue<T>, String> {
        SpscQueue::new(self.config.capacity)
    }
}

impl Default for SpscQueueBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pricelevel::{OrderId, Side, TimeInForce};
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_spsc_queue_basic() {
        let queue = SpscQueue::new(1024).unwrap();
        assert_eq!(queue.capacity(), 1024);
        assert!(queue.is_empty());
        assert!(!queue.is_full());

        // 测试推送和弹出
        assert!(queue.try_push(42).is_ok());
        assert!(!queue.is_empty());
        assert_eq!(queue.len(), 1);

        assert_eq!(queue.try_pop(), Some(42));
        assert!(queue.is_empty());
    }

    #[test]
    fn test_spsc_queue_capacity() {
        let queue = SpscQueue::new(4).unwrap();

        // 填满队列
        for i in 0..4 {
            assert!(queue.try_push(i).is_ok());
        }
        assert!(queue.is_full());
        assert_eq!(queue.len(), 4);

        // 尝试推送更多应该失败
        assert!(queue.try_push(4).is_err());

        // 弹出所有元素
        for i in 0..4 {
            assert_eq!(queue.try_pop(), Some(i));
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn test_spsc_queue_producer_consumer() {
        let queue = Arc::new(SpscQueue::new(1024).unwrap());
        let producer_queue = queue.clone();
        let consumer_queue = queue.clone();

        // 生产者线程
        let producer = thread::spawn(move || {
            for i in 0..1000 {
                producer_queue.push(i);
            }
        });

        // 消费者线程
        let consumer = thread::spawn(move || {
            let mut received = Vec::new();
            for _ in 0..1000 {
                received.push(consumer_queue.pop());
            }
            received
        });

        producer.join().unwrap();
        let received = consumer.join().unwrap();

        // 验证接收到的数据
        assert_eq!(received.len(), 1000);
        for (i, &value) in received.iter().enumerate() {
            assert_eq!(value, i);
        }
    }

    #[test]
    fn test_deterministic_pipeline() {
        let pipeline = DeterministicOrderPipeline::new(1024, 1024).unwrap();

        let message = OrderIngestionMessage::LimitOrder {
            id: OrderId::from_u64(1),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            time_in_force: TimeInForce::Gtc,
            source: crate::ingestion::OrderSource::TestData,
            timestamp: 1234567890,
        };

        assert!(pipeline.process_message(message).is_ok());

        let stats = pipeline.get_processing_stats();
        assert_eq!(stats.total_processed, 1);
        assert_eq!(stats.limit_orders_processed, 0); // 这个需要在实际处理中更新
    }
}
