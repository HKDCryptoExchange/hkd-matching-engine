//! 市场数据路由器
//!
//! 实现智能的市场数据分发和路由系统

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tracing::{info, warn};

use super::multiqueue_broadcast::{
    ConsumerConfig, ConsumerType, MarketDataMessage, MultiqueueBroadcast,
};
use crate::ingestion::OrderIngestionMessage;

/// 路由规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRule {
    /// 规则ID
    pub rule_id: String,
    /// 源条件
    pub source_conditions: Vec<SourceCondition>,
    /// 目标消费者
    pub target_consumers: Vec<String>,
    /// 是否启用
    pub enabled: bool,
    /// 优先级
    pub priority: u32,
}

/// 源条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SourceCondition {
    /// 符号匹配
    SymbolMatch(String),
    /// 消息类型匹配
    MessageTypeMatch(String),
    /// 价格范围
    PriceRange { min: u64, max: u64 },
    /// 数量范围
    QuantityRange { min: u64, max: u64 },
    /// 来源匹配
    SourceMatch(String),
}

/// 路由统计信息
#[derive(Debug, Clone, Default)]
pub struct RoutingStats {
    pub total_messages_routed: u64,
    pub messages_by_rule: HashMap<String, u64>,
    pub messages_by_consumer: HashMap<String, u64>,
    pub routing_errors: u64,
    pub avg_routing_time_ns: u64,
    pub last_routing_time: Option<Instant>,
}

/// 市场数据路由器
pub struct MarketDataRouter {
    /// 广播队列
    broadcast_queue: Arc<MultiqueueBroadcast>,
    /// 路由规则
    routing_rules: Arc<Mutex<Vec<RoutingRule>>>,
    /// 消费者映射
    consumer_mapping: Arc<Mutex<HashMap<String, ConsumerInfo>>>,
    /// 统计信息
    stats: Arc<Mutex<RoutingStats>>,
    /// 是否正在运行
    is_running: Arc<std::sync::atomic::AtomicBool>,
}

/// 消费者信息
#[derive(Debug, Clone)]
pub struct ConsumerInfo {
    pub consumer_id: String,
    pub consumer_type: ConsumerType,
    pub subscribed_symbols: Vec<String>,
    pub subscribed_message_types: Vec<String>,
    pub created_at: Instant,
    pub last_activity: Option<Instant>,
}

impl MarketDataRouter {
    /// 创建新的市场数据路由器
    pub fn new(broadcast_queue: Arc<MultiqueueBroadcast>) -> Self {
        Self {
            broadcast_queue,
            routing_rules: Arc::new(Mutex::new(Vec::new())),
            consumer_mapping: Arc::new(Mutex::new(HashMap::new())),
            stats: Arc::new(Mutex::new(RoutingStats::default())),
            is_running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// 添加路由规则
    pub fn add_routing_rule(&self, rule: RoutingRule) -> Result<(), String> {
        let mut rules = self.routing_rules.lock().unwrap();

        // 检查规则ID是否已存在
        if rules.iter().any(|r| r.rule_id == rule.rule_id) {
            return Err(format!("Routing rule {} already exists", rule.rule_id));
        }

        rules.push(rule);
        rules.sort_by(|a, b| b.priority.cmp(&a.priority)); // 按优先级排序

        info!("添加路由规则: {}", rules.last().unwrap().rule_id);
        Ok(())
    }

    /// 移除路由规则
    pub fn remove_routing_rule(&self, rule_id: &str) -> Result<(), String> {
        let mut rules = self.routing_rules.lock().unwrap();
        let initial_len = rules.len();
        rules.retain(|r| r.rule_id != rule_id);

        if rules.len() == initial_len {
            return Err(format!("Routing rule {} not found", rule_id));
        }

        info!("移除路由规则: {}", rule_id);
        Ok(())
    }

    /// 注册消费者
    pub fn register_consumer(&self, consumer_info: ConsumerInfo) -> Result<(), String> {
        let consumer_id = consumer_info.consumer_id.clone();

        // 添加到消费者映射
        {
            let mut mapping = self.consumer_mapping.lock().unwrap();
            mapping.insert(consumer_id.clone(), consumer_info.clone());
        }

        // 添加到广播队列
        let consumer_config = ConsumerConfig {
            consumer_id: consumer_id.clone(),
            consumer_type: consumer_info.consumer_type.clone(),
            busy_wait: false,
            max_retries: 3,
            retry_interval_us: 1000,
        };

        self.broadcast_queue.add_consumer(consumer_config)?;

        info!("注册消费者: {}", consumer_id);
        Ok(())
    }

    /// 注销消费者
    pub fn unregister_consumer(&self, consumer_id: &str) -> Result<(), String> {
        // 从消费者映射中移除
        {
            let mut mapping = self.consumer_mapping.lock().unwrap();
            mapping.remove(consumer_id);
        }

        // 从广播队列中移除
        self.broadcast_queue.remove_consumer(consumer_id)?;

        info!("注销消费者: {}", consumer_id);
        Ok(())
    }

    /// 路由市场数据消息
    pub fn route_market_data(&self, message: MarketDataMessage) -> Result<(), String> {
        let start_time = Instant::now();

        // 获取路由规则
        let rules = self.routing_rules.lock().unwrap();

        // 查找匹配的规则
        let mut matched_consumers = Vec::new();

        for rule in rules.iter() {
            if !rule.enabled {
                continue;
            }

            if self.matches_rule(&message, rule) {
                matched_consumers.extend(rule.target_consumers.clone());
            }
        }

        // 如果没有匹配的规则，使用默认路由
        if matched_consumers.is_empty() {
            matched_consumers = self.get_default_consumers(&message);
        }

        // 发送消息到匹配的消费者
        for consumer_id in matched_consumers {
            if let Err(e) = self.broadcast_queue.send_message(message.clone()) {
                warn!("发送消息到消费者 {} 失败: {}", consumer_id, e);
                self.record_routing_error();
            } else {
                self.update_routing_stats(&consumer_id, start_time);
            }
        }

        Ok(())
    }

    /// 检查消息是否匹配规则
    fn matches_rule(&self, message: &MarketDataMessage, rule: &RoutingRule) -> bool {
        for condition in &rule.source_conditions {
            if !self.matches_condition(message, condition) {
                return false;
            }
        }
        true
    }

    /// 检查消息是否匹配条件
    fn matches_condition(&self, message: &MarketDataMessage, condition: &SourceCondition) -> bool {
        match condition {
            SourceCondition::SymbolMatch(symbol) => match message {
                MarketDataMessage::OrderBookUpdate {
                    symbol: msg_symbol, ..
                } => msg_symbol == symbol,
                MarketDataMessage::TradeExecution {
                    symbol: msg_symbol, ..
                } => msg_symbol == symbol,
                MarketDataMessage::PriceLevelUpdate {
                    symbol: msg_symbol, ..
                } => msg_symbol == symbol,
                MarketDataMessage::MarketStatusUpdate {
                    symbol: msg_symbol, ..
                } => msg_symbol == symbol,
            },
            SourceCondition::MessageTypeMatch(msg_type) => match message {
                MarketDataMessage::OrderBookUpdate { .. } => msg_type == "OrderBookUpdate",
                MarketDataMessage::TradeExecution { .. } => msg_type == "TradeExecution",
                MarketDataMessage::PriceLevelUpdate { .. } => msg_type == "PriceLevelUpdate",
                MarketDataMessage::MarketStatusUpdate { .. } => msg_type == "MarketStatusUpdate",
            },
            SourceCondition::PriceRange { min, max } => match message {
                MarketDataMessage::OrderBookUpdate {
                    best_bid, best_ask, ..
                } => {
                    (best_bid.map_or(false, |p| p >= *min && p <= *max))
                        || (best_ask.map_or(false, |p| p >= *min && p <= *max))
                },
                MarketDataMessage::TradeExecution { price, .. } => price >= min && price <= max,
                MarketDataMessage::PriceLevelUpdate { price, .. } => price >= min && price <= max,
                _ => false,
            },
            SourceCondition::QuantityRange { min, max } => match message {
                MarketDataMessage::OrderBookUpdate {
                    bid_quantity,
                    ask_quantity,
                    ..
                } => {
                    (bid_quantity >= min && bid_quantity <= max)
                        || (ask_quantity >= min && ask_quantity <= max)
                },
                MarketDataMessage::TradeExecution { quantity, .. } => {
                    quantity >= min && quantity <= max
                },
                MarketDataMessage::PriceLevelUpdate { quantity, .. } => {
                    quantity >= min && quantity <= max
                },
                _ => false,
            },
            SourceCondition::SourceMatch(_) => {
                // 这里可以根据需要实现来源匹配逻辑
                true
            },
        }
    }

    /// 获取默认消费者
    fn get_default_consumers(&self, message: &MarketDataMessage) -> Vec<String> {
        let mapping = self.consumer_mapping.lock().unwrap();
        let mut consumers = Vec::new();

        for (consumer_id, consumer_info) in mapping.iter() {
            // 检查消费者是否订阅了该符号
            let symbol = match message {
                MarketDataMessage::OrderBookUpdate { symbol, .. } => symbol,
                MarketDataMessage::TradeExecution { symbol, .. } => symbol,
                MarketDataMessage::PriceLevelUpdate { symbol, .. } => symbol,
                MarketDataMessage::MarketStatusUpdate { symbol, .. } => symbol,
            };

            if consumer_info.subscribed_symbols.is_empty()
                || consumer_info.subscribed_symbols.contains(symbol)
            {
                consumers.push(consumer_id.clone());
            }
        }

        consumers
    }

    /// 更新路由统计信息
    fn update_routing_stats(&self, consumer_id: &str, start_time: Instant) {
        let routing_time = start_time.elapsed().as_nanos() as u64;
        let mut stats = self.stats.lock().unwrap();

        stats.total_messages_routed += 1;
        stats.last_routing_time = Some(Instant::now());

        // 更新按消费者统计
        *stats
            .messages_by_consumer
            .entry(consumer_id.to_string())
            .or_insert(0) += 1;

        // 更新平均路由时间
        stats.avg_routing_time_ns = (stats.avg_routing_time_ns * (stats.total_messages_routed - 1)
            + routing_time)
            / stats.total_messages_routed;
    }

    /// 记录路由错误
    fn record_routing_error(&self) {
        let mut stats = self.stats.lock().unwrap();
        stats.routing_errors += 1;
    }

    /// 启动路由器
    pub fn start(&self) {
        self.is_running
            .store(true, std::sync::atomic::Ordering::Relaxed);
        info!("市场数据路由器已启动");
    }

    /// 停止路由器
    pub fn stop(&self) {
        self.is_running
            .store(false, std::sync::atomic::Ordering::Relaxed);
        info!("市场数据路由器已停止");
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> RoutingStats {
        self.stats.lock().unwrap().clone()
    }

    /// 获取消费者列表
    pub fn get_consumers(&self) -> Vec<ConsumerInfo> {
        let mapping = self.consumer_mapping.lock().unwrap();
        mapping.values().cloned().collect()
    }

    /// 获取路由规则列表
    pub fn get_routing_rules(&self) -> Vec<RoutingRule> {
        let rules = self.routing_rules.lock().unwrap();
        rules.clone()
    }

    /// 从订单消息生成市场数据消息
    pub fn convert_order_to_market_data(
        &self,
        order_message: &OrderIngestionMessage,
    ) -> Option<MarketDataMessage> {
        match order_message {
            OrderIngestionMessage::LimitOrder {
                price,
                quantity,
                side,
                ..
            } => {
                Some(MarketDataMessage::PriceLevelUpdate {
                    symbol: "BTC/USD".to_string(), // 这里应该从配置或上下文获取
                    price: *price,
                    quantity: *quantity,
                    side: *side,
                    level: 0, // 这里需要根据实际订单簿状态计算
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                })
            },
            OrderIngestionMessage::MarketOrder { .. } => {
                // 市价单通常不会直接生成价格级别更新
                None
            },
            _ => None,
        }
    }
}

/// 市场数据路由器构建器
pub struct MarketDataRouterBuilder {
    broadcast_queue: Option<Arc<MultiqueueBroadcast>>,
    default_rules: bool,
}

impl MarketDataRouterBuilder {
    pub fn new() -> Self {
        Self {
            broadcast_queue: None,
            default_rules: true,
        }
    }

    pub fn broadcast_queue(mut self, queue: Arc<MultiqueueBroadcast>) -> Self {
        self.broadcast_queue = Some(queue);
        self
    }

    pub fn default_rules(mut self, enabled: bool) -> Self {
        self.default_rules = enabled;
        self
    }

    pub fn build(self) -> Result<MarketDataRouter, String> {
        let broadcast_queue = self.broadcast_queue.ok_or("Broadcast queue is required")?;

        let router = MarketDataRouter::new(broadcast_queue);

        if self.default_rules {
            // 添加默认路由规则
            router.add_default_rules()?;
        }

        Ok(router)
    }
}

impl MarketDataRouter {
    /// 添加默认路由规则
    fn add_default_rules(&self) -> Result<(), String> {
        // 添加交易策略规则
        let trading_rule = RoutingRule {
            rule_id: "trading_strategy_rule".to_string(),
            source_conditions: vec![
                SourceCondition::MessageTypeMatch("OrderBookUpdate".to_string()),
                SourceCondition::MessageTypeMatch("TradeExecution".to_string()),
            ],
            target_consumers: vec!["trading_strategy".to_string()],
            enabled: true,
            priority: 100,
        };
        self.add_routing_rule(trading_rule)?;

        // 添加风控规则
        let risk_rule = RoutingRule {
            rule_id: "risk_management_rule".to_string(),
            source_conditions: vec![SourceCondition::MessageTypeMatch(
                "TradeExecution".to_string(),
            )],
            target_consumers: vec!["risk_management".to_string()],
            enabled: true,
            priority: 90,
        };
        self.add_routing_rule(risk_rule)?;

        // 添加日志规则
        let logging_rule = RoutingRule {
            rule_id: "logging_rule".to_string(),
            source_conditions: vec![SourceCondition::MessageTypeMatch(
                "TradeExecution".to_string(),
            )],
            target_consumers: vec!["logging".to_string()],
            enabled: true,
            priority: 50,
        };
        self.add_routing_rule(logging_rule)?;

        Ok(())
    }
}

impl Default for MarketDataRouterBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::multiqueue_broadcast::BroadcastQueueBuilder;
    use super::*;
    use pricelevel::Side;

    #[test]
    fn test_market_data_router_basic() {
        let broadcast_queue =
            Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        let router = MarketDataRouterBuilder::new()
            .broadcast_queue(broadcast_queue.clone())
            .default_rules(false)
            .build()
            .unwrap();

        // 注册消费者
        let consumer_info = ConsumerInfo {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            subscribed_symbols: vec!["BTC/USD".to_string()],
            subscribed_message_types: vec!["OrderBookUpdate".to_string()],
            created_at: Instant::now(),
            last_activity: None,
        };
        router.register_consumer(consumer_info).unwrap();

        // 添加路由规则
        let rule = RoutingRule {
            rule_id: "test_rule".to_string(),
            source_conditions: vec![SourceCondition::SymbolMatch("BTC/USD".to_string())],
            target_consumers: vec!["test_consumer".to_string()],
            enabled: true,
            priority: 100,
        };
        router.add_routing_rule(rule).unwrap();

        // 路由消息
        let message = MarketDataMessage::OrderBookUpdate {
            symbol: "BTC/USD".to_string(),
            best_bid: Some(50000),
            best_ask: Some(50001),
            bid_quantity: 100,
            ask_quantity: 100,
            timestamp: 1234567890,
        };

        assert!(router.route_market_data(message).is_ok());

        let stats = router.get_stats();
        assert_eq!(stats.total_messages_routed, 1);
    }

    #[test]
    fn test_routing_conditions() {
        let broadcast_queue =
            Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        let router = MarketDataRouter::new(broadcast_queue);

        let message = MarketDataMessage::TradeExecution {
            symbol: "BTC/USD".to_string(),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            trade_id: "trade_123".to_string(),
            timestamp: 1234567890,
        };

        // 测试符号匹配
        let symbol_condition = SourceCondition::SymbolMatch("BTC/USD".to_string());
        assert!(router.matches_condition(&message, &symbol_condition));

        let wrong_symbol_condition = SourceCondition::SymbolMatch("ETH/USD".to_string());
        assert!(!router.matches_condition(&message, &wrong_symbol_condition));

        // 测试消息类型匹配
        let message_type_condition =
            SourceCondition::MessageTypeMatch("TradeExecution".to_string());
        assert!(router.matches_condition(&message, &message_type_condition));

        // 测试价格范围
        let price_range_condition = SourceCondition::PriceRange {
            min: 49000,
            max: 51000,
        };
        assert!(router.matches_condition(&message, &price_range_condition));

        let wrong_price_range_condition = SourceCondition::PriceRange {
            min: 60000,
            max: 70000,
        };
        assert!(!router.matches_condition(&message, &wrong_price_range_condition));

        // 测试数量范围
        let quantity_range_condition = SourceCondition::QuantityRange { min: 50, max: 200 };
        assert!(router.matches_condition(&message, &quantity_range_condition));
    }
}
