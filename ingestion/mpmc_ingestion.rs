//! Crossbeam-channel MPMC多源订单流摄取系统
//!
//! 实现高性能的多生产者多消费者订单摄取管道

use super::order_router::OrderRouter;
use crossbeam_channel::{bounded, unbounded, Receiver, Sender, TryRecvError, TrySendError};
use pricelevel::{OrderId, Side, TimeInForce};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use tracing::info;

/// 订单摄取消息类型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OrderIngestionMessage {
    /// 限价单
    LimitOrder {
        id: OrderId,
        price: u64,
        quantity: u64,
        side: Side,
        time_in_force: TimeInForce,
        source: OrderSource,
        timestamp: u64,
    },
    /// 市价单
    MarketOrder {
        id: OrderId,
        quantity: u64,
        side: Side,
        source: OrderSource,
        timestamp: u64,
    },
    /// 取消订单
    CancelOrder {
        id: OrderId,
        source: OrderSource,
        timestamp: u64,
    },
    /// 修改订单
    ModifyOrder {
        id: OrderId,
        new_price: Option<u64>,
        new_quantity: Option<u64>,
        source: OrderSource,
        timestamp: u64,
    },
    /// 系统控制消息
    SystemControl(SystemControlMessage),
}

/// 订单来源标识
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum OrderSource {
    /// REST API
    RestApi,
    /// WebSocket连接
    WebSocket(String),
    /// FIX协议
    FixProtocol(String),
    /// 内部系统
    InternalSystem(String),
    /// 测试数据
    TestData,
}

/// 系统控制消息
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SystemControlMessage {
    /// 开始市场数据
    StartMarketData,
    /// 停止市场数据
    StopMarketData,
    /// 系统关闭
    Shutdown,
    /// 健康检查
    HealthCheck,
}

/// 订单摄取统计信息
#[derive(Debug, Clone, Default)]
pub struct IngestionStats {
    pub total_messages: u64,
    pub limit_orders: u64,
    pub market_orders: u64,
    pub cancel_orders: u64,
    pub modify_orders: u64,
    pub system_controls: u64,
    pub errors: u64,
    pub last_message_time: Option<Instant>,
    pub messages_per_second: f64,
}

/// MPMC订单摄取器
pub struct MpmcOrderIngestion {
    /// 订单消息发送器
    order_sender: Sender<OrderIngestionMessage>,
    /// 订单消息接收器
    order_receiver: Receiver<OrderIngestionMessage>,
    /// 市场数据发送器（无界通道，避免反压）
    market_data_sender: Sender<OrderIngestionMessage>,
    /// 市场数据接收器
    market_data_receiver: Receiver<OrderIngestionMessage>,
    /// 统计信息
    stats: Arc<std::sync::Mutex<IngestionStats>>,
    /// 是否正在运行
    is_running: Arc<std::sync::atomic::AtomicBool>,
}

impl MpmcOrderIngestion {
    /// 创建新的MPMC订单摄取器
    pub fn new(order_channel_capacity: usize, enable_market_data: bool) -> Self {
        // 订单通道使用有界通道进行流量控制
        let (order_sender, order_receiver) = bounded(order_channel_capacity);

        // 市场数据通道使用无界通道避免反压
        let (market_data_sender, market_data_receiver) = if enable_market_data {
            unbounded()
        } else {
            bounded(0) // 禁用市场数据
        };

        Self {
            order_sender,
            order_receiver,
            market_data_sender,
            market_data_receiver,
            stats: Arc::new(std::sync::Mutex::new(IngestionStats::default())),
            is_running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// 获取订单消息发送器
    pub fn get_order_sender(&self) -> Sender<OrderIngestionMessage> {
        self.order_sender.clone()
    }

    /// 获取市场数据发送器
    pub fn get_market_data_sender(&self) -> Sender<OrderIngestionMessage> {
        self.market_data_sender.clone()
    }

    /// 获取订单消息接收器
    pub fn get_order_receiver(&self) -> Receiver<OrderIngestionMessage> {
        self.order_receiver.clone()
    }

    /// 获取市场数据接收器
    pub fn get_market_data_receiver(&self) -> Receiver<OrderIngestionMessage> {
        self.market_data_receiver.clone()
    }

    /// 发送订单消息
    pub fn send_order(
        &self,
        message: OrderIngestionMessage,
    ) -> Result<(), TrySendError<OrderIngestionMessage>> {
        self.update_stats(&message);
        self.order_sender.try_send(message)
    }

    /// 发送市场数据消息
    pub fn send_market_data(
        &self,
        message: OrderIngestionMessage,
    ) -> Result<(), TrySendError<OrderIngestionMessage>> {
        self.update_stats(&message);
        self.market_data_sender.try_send(message)
    }

    /// 尝试接收订单消息
    pub fn try_recv_order(&self) -> Result<OrderIngestionMessage, TryRecvError> {
        self.order_receiver.try_recv()
    }

    /// 尝试接收市场数据消息
    pub fn try_recv_market_data(&self) -> Result<OrderIngestionMessage, TryRecvError> {
        self.market_data_receiver.try_recv()
    }

    /// 阻塞接收订单消息
    pub fn recv_order(&self) -> Result<OrderIngestionMessage, crossbeam_channel::RecvError> {
        self.order_receiver.recv()
    }

    /// 阻塞接收市场数据消息
    pub fn recv_market_data(&self) -> Result<OrderIngestionMessage, crossbeam_channel::RecvError> {
        self.market_data_receiver.recv()
    }

    /// 启动摄取器
    pub fn start(&self) {
        self.is_running
            .store(true, std::sync::atomic::Ordering::Relaxed);
        info!("MPMC订单摄取器已启动");
    }

    /// 停止摄取器
    pub fn stop(&self) {
        self.is_running
            .store(false, std::sync::atomic::Ordering::Relaxed);
        info!("MPMC订单摄取器已停止");
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> IngestionStats {
        self.stats.lock().unwrap().clone()
    }

    /// 更新统计信息
    fn update_stats(&self, message: &OrderIngestionMessage) {
        let mut stats = self.stats.lock().unwrap();
        stats.total_messages += 1;
        stats.last_message_time = Some(Instant::now());

        match message {
            OrderIngestionMessage::LimitOrder { .. } => stats.limit_orders += 1,
            OrderIngestionMessage::MarketOrder { .. } => stats.market_orders += 1,
            OrderIngestionMessage::CancelOrder { .. } => stats.cancel_orders += 1,
            OrderIngestionMessage::ModifyOrder { .. } => stats.modify_orders += 1,
            OrderIngestionMessage::SystemControl(_) => stats.system_controls += 1,
        }

        // 计算每秒消息数
        if let Some(last_time) = stats.last_message_time {
            let elapsed = last_time.elapsed().as_secs_f64();
            if elapsed > 0.0 {
                stats.messages_per_second = stats.total_messages as f64 / elapsed;
            }
        }
    }

    /// 记录错误
    pub fn record_error(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.errors += 1;
    }
}

/// 订单摄取器构建器
pub struct OrderIngestionBuilder {
    order_channel_capacity: usize,
    enable_market_data: bool,
    enable_flow_control: bool,
    enable_metrics: bool,
}

impl OrderIngestionBuilder {
    pub fn new() -> Self {
        Self {
            order_channel_capacity: 10_000,
            enable_market_data: true,
            enable_flow_control: true,
            enable_metrics: true,
        }
    }

    pub fn order_channel_capacity(mut self, capacity: usize) -> Self {
        self.order_channel_capacity = capacity;
        self
    }

    pub fn enable_market_data(mut self, enable: bool) -> Self {
        self.enable_market_data = enable;
        self
    }

    pub fn enable_flow_control(mut self, enable: bool) -> Self {
        self.enable_flow_control = enable;
        self
    }

    pub fn enable_metrics(mut self, enable: bool) -> Self {
        self.enable_metrics = enable;
        self
    }

    pub fn build(self) -> MpmcOrderIngestion {
        MpmcOrderIngestion::new(self.order_channel_capacity, self.enable_market_data)
    }
}

impl Default for OrderIngestionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 多源订单摄取管理器
pub struct MultiSourceOrderIngestion {
    /// 主摄取器
    main_ingestion: MpmcOrderIngestion,
    /// 按来源分组的摄取器
    source_ingestions: std::collections::HashMap<OrderSource, MpmcOrderIngestion>,
    /// 订单路由器
    router: Arc<OrderRouter>,
}

impl MultiSourceOrderIngestion {
    /// 创建多源订单摄取管理器
    pub fn new() -> Self {
        let main_ingestion = OrderIngestionBuilder::new()
            .order_channel_capacity(50_000)
            .build();

        Self {
            main_ingestion,
            source_ingestions: std::collections::HashMap::new(),
            router: Arc::new(OrderRouter::new()),
        }
    }

    /// 添加订单源
    pub fn add_source(&mut self, source: OrderSource) -> Sender<OrderIngestionMessage> {
        let ingestion = OrderIngestionBuilder::new()
            .order_channel_capacity(5_000)
            .build();

        let sender = ingestion.get_order_sender();
        self.source_ingestions.insert(source, ingestion);
        sender
    }

    /// 启动所有摄取器
    pub fn start_all(&self) {
        self.main_ingestion.start();
        for ingestion in self.source_ingestions.values() {
            ingestion.start();
        }
        info!("所有订单摄取器已启动");
    }

    /// 停止所有摄取器
    pub fn stop_all(&self) {
        self.main_ingestion.stop();
        for ingestion in self.source_ingestions.values() {
            ingestion.stop();
        }
        info!("所有订单摄取器已停止");
    }

    /// 获取主摄取器
    pub fn get_main_ingestion(&self) -> &MpmcOrderIngestion {
        &self.main_ingestion
    }

    /// 获取统计信息
    pub fn get_combined_stats(&self) -> IngestionStats {
        let mut combined_stats = self.main_ingestion.get_stats();

        for ingestion in self.source_ingestions.values() {
            let stats = ingestion.get_stats();
            combined_stats.total_messages += stats.total_messages;
            combined_stats.limit_orders += stats.limit_orders;
            combined_stats.market_orders += stats.market_orders;
            combined_stats.cancel_orders += stats.cancel_orders;
            combined_stats.modify_orders += stats.modify_orders;
            combined_stats.system_controls += stats.system_controls;
            combined_stats.errors += stats.errors;
        }

        combined_stats
    }
}

impl Default for MultiSourceOrderIngestion {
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
    fn test_mpmc_ingestion_basic() {
        let ingestion = MpmcOrderIngestion::new(1000, true);
        let sender = ingestion.get_order_sender();
        let receiver = ingestion.get_order_receiver();

        // 测试发送和接收
        let message = OrderIngestionMessage::LimitOrder {
            id: OrderId::from_u64(1),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            time_in_force: TimeInForce::Gtc,
            source: OrderSource::TestData,
            timestamp: 1234567890,
        };

        assert!(ingestion.send_order(message.clone()).is_ok());
        assert_eq!(ingestion.try_recv_order().unwrap(), message);
    }

    #[test]
    fn test_mpmc_ingestion_multiple_producers() {
        let ingestion = MpmcOrderIngestion::new(1000, true);
        let sender = ingestion.get_order_sender();

        // 启动多个生产者线程
        let mut handles = vec![];
        for i in 0..4 {
            let sender = sender.clone();
            let handle = thread::spawn(move || {
                for j in 0..100 {
                    let message = OrderIngestionMessage::LimitOrder {
                        id: OrderId::from_u64(i * 100 + j),
                        price: 50000 + j,
                        quantity: 100,
                        side: if j % 2 == 0 { Side::Buy } else { Side::Sell },
                        time_in_force: TimeInForce::Gtc,
                        source: OrderSource::TestData,
                        timestamp: 1234567890,
                    };
                    sender.send(message).unwrap();
                }
            });
            handles.push(handle);
        }

        // 等待所有生产者完成
        for handle in handles {
            handle.join().unwrap();
        }

        // 验证统计信息
        let stats = ingestion.get_stats();
        assert_eq!(stats.total_messages, 400);
        assert_eq!(stats.limit_orders, 400);
    }

    #[test]
    fn test_flow_control() {
        let ingestion = MpmcOrderIngestion::new(10, true); // 小容量测试流量控制
        let sender = ingestion.get_order_sender();

        // 填满通道
        for i in 0..10 {
            let message = OrderIngestionMessage::LimitOrder {
                id: OrderId::from_u64(i),
                price: 50000,
                quantity: 100,
                side: Side::Buy,
                time_in_force: TimeInForce::Gtc,
                source: OrderSource::TestData,
                timestamp: 1234567890,
            };
            assert!(ingestion.send_order(message).is_ok());
        }

        // 尝试发送更多消息应该失败
        let message = OrderIngestionMessage::LimitOrder {
            id: OrderId::from_u64(11),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            time_in_force: TimeInForce::Gtc,
            source: OrderSource::TestData,
            timestamp: 1234567890,
        };
        assert!(ingestion.send_order(message).is_err());
    }
}
