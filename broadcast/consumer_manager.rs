//! 消费者管理器
//!
//! 实现市场数据消费者的生命周期管理和监控

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tracing::{error, info, warn};

use super::market_data_router::{ConsumerInfo, MarketDataRouter};
use super::multiqueue_broadcast::{MultiqueueBroadcast, ConsumerType};

/// 消费者状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConsumerStatus {
    /// 活跃
    Active,
    /// 空闲
    Idle,
    /// 错误
    Error,
    /// 离线
    Offline,
}

/// 消费者健康信息
#[derive(Debug, Clone)]
pub struct ConsumerHealth {
    pub consumer_id: String,
    pub status: ConsumerStatus,
    pub last_heartbeat: Option<Instant>,
    pub error_count: u64,
    pub last_error: Option<String>,
    pub avg_processing_time_ns: u64,
    pub messages_processed: u64,
    pub lag_messages: u64,
}

/// 消费者管理器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumerManagerConfig {
    /// 心跳间隔（秒）
    pub heartbeat_interval: u64,
    /// 超时时间（秒）
    pub timeout_seconds: u64,
    /// 最大错误数
    pub max_errors: u64,
    /// 是否启用自动恢复
    pub auto_recovery: bool,
    /// 恢复重试间隔（秒）
    pub recovery_retry_interval: u64,
    /// 最大恢复重试次数
    pub max_recovery_retries: u64,
}

impl Default for ConsumerManagerConfig {
    fn default() -> Self {
        Self {
            heartbeat_interval: 30,
            timeout_seconds: 60,
            max_errors: 10,
            auto_recovery: true,
            recovery_retry_interval: 5,
            max_recovery_retries: 3,
        }
    }
}

/// 消费者管理器
pub struct ConsumerManager {
    /// 广播队列
    broadcast_queue: Arc<MultiqueueBroadcast>,
    /// 市场数据路由器
    router: Arc<MarketDataRouter>,
    /// 消费者健康信息
    consumer_health: Arc<Mutex<HashMap<String, ConsumerHealth>>>,
    /// 配置
    config: ConsumerManagerConfig,
    /// 是否正在运行
    is_running: Arc<std::sync::atomic::AtomicBool>,
    /// 恢复重试计数
    recovery_retries: Arc<Mutex<HashMap<String, u64>>>,
}

impl ConsumerManager {
    /// 创建新的消费者管理器
    pub fn new(
        broadcast_queue: Arc<MultiqueueBroadcast>,
        router: Arc<MarketDataRouter>,
        config: ConsumerManagerConfig,
    ) -> Self {
        Self {
            broadcast_queue,
            router,
            consumer_health: Arc::new(Mutex::new(HashMap::new())),
            config,
            is_running: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            recovery_retries: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 注册消费者
    pub fn register_consumer(&self, consumer_info: ConsumerInfo) -> Result<(), String> {
        let consumer_id = consumer_info.consumer_id.clone();

        // 注册到路由器
        self.router.register_consumer(consumer_info.clone())?;

        // 初始化健康信息
        let health = ConsumerHealth {
            consumer_id: consumer_id.clone(),
            status: ConsumerStatus::Active,
            last_heartbeat: Some(Instant::now()),
            error_count: 0,
            last_error: None,
            avg_processing_time_ns: 0,
            messages_processed: 0,
            lag_messages: 0,
        };

        {
            let mut health_map = self.consumer_health.lock().unwrap();
            health_map.insert(consumer_id.clone(), health);
        }

        info!("注册消费者: {}", consumer_id);
        Ok(())
    }

    /// 注销消费者
    pub fn unregister_consumer(&self, consumer_id: &str) -> Result<(), String> {
        // 从路由器注销
        self.router.unregister_consumer(consumer_id)?;

        // 移除健康信息
        {
            let mut health_map = self.consumer_health.lock().unwrap();
            health_map.remove(consumer_id);
        }

        // 移除恢复重试计数
        {
            let mut retries = self.recovery_retries.lock().unwrap();
            retries.remove(consumer_id);
        }

        info!("注销消费者: {}", consumer_id);
        Ok(())
    }

    /// 更新消费者心跳
    pub fn update_heartbeat(&self, consumer_id: &str) -> Result<(), String> {
        let mut health_map = self.consumer_health.lock().unwrap();

        if let Some(health) = health_map.get_mut(consumer_id) {
            health.last_heartbeat = Some(Instant::now());
            health.status = ConsumerStatus::Active;
            health.error_count = 0; // 重置错误计数
            health.last_error = None;
        } else {
            return Err(format!("Consumer {} not found", consumer_id));
        }

        Ok(())
    }

    /// 记录消费者错误
    pub fn record_error(&self, consumer_id: &str, error: String) {
        let mut health_map = self.consumer_health.lock().unwrap();

        if let Some(health) = health_map.get_mut(consumer_id) {
            health.error_count += 1;
            health.last_error = Some(error.clone());

            if health.error_count >= self.config.max_errors {
                health.status = ConsumerStatus::Error;
                warn!("消费者 {} 错误次数过多，状态设为错误", consumer_id);

                // 尝试自动恢复
                if self.config.auto_recovery {
                    self.schedule_recovery(consumer_id);
                }
            }
        }
    }

    /// 更新消费者处理统计
    pub fn update_processing_stats(&self, consumer_id: &str, processing_time_ns: u64) {
        let mut health_map = self.consumer_health.lock().unwrap();

        if let Some(health) = health_map.get_mut(consumer_id) {
            health.messages_processed += 1;

            // 更新平均处理时间
            health.avg_processing_time_ns = (health.avg_processing_time_ns
                * (health.messages_processed - 1)
                + processing_time_ns)
                / health.messages_processed;
        }
    }

    /// 更新消费者延迟
    pub fn update_lag(&self, consumer_id: &str, lag_messages: u64) {
        let mut health_map = self.consumer_health.lock().unwrap();

        if let Some(health) = health_map.get_mut(consumer_id) {
            health.lag_messages = lag_messages;

            // 如果延迟过高，标记为错误状态
            if lag_messages > 1000 {
                // 可配置的阈值
                health.status = ConsumerStatus::Error;
                warn!("消费者 {} 延迟过高: {} 消息", consumer_id, lag_messages);
            }
        }
    }

    /// 安排恢复
    fn schedule_recovery(&self, consumer_id: &str) {
        let manager = self.clone();
        let consumer_id = consumer_id.to_string();

        thread::spawn(move || {
            let mut retry_count = 0;
            let max_retries = manager.config.max_recovery_retries;

            while retry_count < max_retries {
                thread::sleep(Duration::from_secs(manager.config.recovery_retry_interval));

                // 尝试恢复消费者
                if let Err(e) = manager.attempt_recovery(&consumer_id) {
                    retry_count += 1;
                    warn!(
                        "消费者 {} 恢复失败 (尝试 {}/{}): {}",
                        consumer_id, retry_count, max_retries, e
                    );
                } else {
                    info!("消费者 {} 恢复成功", consumer_id);
                    return;
                }
            }

            error!("消费者 {} 恢复失败，已达到最大重试次数", consumer_id);
        });
    }

    /// 尝试恢复消费者
    fn attempt_recovery(&self, consumer_id: &str) -> Result<(), String> {
        // 这里可以实现具体的恢复逻辑
        // 比如重新连接、重置状态等

        let mut health_map = self.consumer_health.lock().unwrap();

        if let Some(health) = health_map.get_mut(consumer_id) {
            health.status = ConsumerStatus::Active;
            health.error_count = 0;
            health.last_error = None;
            health.last_heartbeat = Some(Instant::now());
        }

        Ok(())
    }

    /// 启动消费者管理器
    pub fn start(&self) {
        self.is_running
            .store(true, std::sync::atomic::Ordering::Relaxed);

        // 启动健康检查循环
        let manager = self.clone();
        thread::spawn(move || {
            manager.health_check_loop();
        });

        info!("消费者管理器已启动");
    }

    /// 停止消费者管理器
    pub fn stop(&self) {
        self.is_running
            .store(false, std::sync::atomic::Ordering::Relaxed);
        info!("消费者管理器已停止");
    }

    /// 健康检查循环
    fn health_check_loop(&self) {
        let interval = std::time::Duration::from_secs(self.config.heartbeat_interval);

        while self.is_running.load(std::sync::atomic::Ordering::Relaxed) {
            thread::sleep(interval);
            self.perform_health_check();
        }
    }

    /// 执行健康检查
    fn perform_health_check(&self) {
        let now = Instant::now();
        let timeout = Duration::from_secs(self.config.timeout_seconds);
        let mut health_map = self.consumer_health.lock().unwrap();

        for (consumer_id, health) in health_map.iter_mut() {
            // 检查心跳超时
            if let Some(last_heartbeat) = health.last_heartbeat {
                if now.duration_since(last_heartbeat) > timeout {
                    health.status = ConsumerStatus::Offline;
                    warn!("消费者 {} 心跳超时", consumer_id);
                }
            }

            // 检查错误状态
            if health.error_count >= self.config.max_errors {
                health.status = ConsumerStatus::Error;
            }

            // 检查延迟
            if health.lag_messages > 1000 {
                health.status = ConsumerStatus::Error;
            }
        }
    }

    /// 获取消费者健康信息
    pub fn get_consumer_health(&self, consumer_id: &str) -> Option<ConsumerHealth> {
        let health_map = self.consumer_health.lock().unwrap();
        health_map.get(consumer_id).cloned()
    }

    /// 获取所有消费者健康信息
    pub fn get_all_consumer_health(&self) -> Vec<ConsumerHealth> {
        let health_map = self.consumer_health.lock().unwrap();
        health_map.values().cloned().collect()
    }

    /// 获取活跃消费者数量
    pub fn get_active_consumer_count(&self) -> usize {
        let health_map = self.consumer_health.lock().unwrap();
        health_map
            .values()
            .filter(|h| h.status == ConsumerStatus::Active)
            .count()
    }

    /// 获取错误消费者数量
    pub fn get_error_consumer_count(&self) -> usize {
        let health_map = self.consumer_health.lock().unwrap();
        health_map
            .values()
            .filter(|h| h.status == ConsumerStatus::Error)
            .count()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running.load(std::sync::atomic::Ordering::Relaxed)
    }
}

impl Clone for ConsumerManager {
    fn clone(&self) -> Self {
        Self {
            broadcast_queue: self.broadcast_queue.clone(),
            router: self.router.clone(),
            consumer_health: self.consumer_health.clone(),
            config: self.config.clone(),
            is_running: self.is_running.clone(),
            recovery_retries: self.recovery_retries.clone(),
        }
    }
}

/// 消费者管理器构建器
pub struct ConsumerManagerBuilder {
    config: ConsumerManagerConfig,
}

impl ConsumerManagerBuilder {
    pub fn new() -> Self {
        Self {
            config: ConsumerManagerConfig::default(),
        }
    }

    pub fn heartbeat_interval(mut self, interval: u64) -> Self {
        self.config.heartbeat_interval = interval;
        self
    }

    pub fn timeout_seconds(mut self, timeout: u64) -> Self {
        self.config.timeout_seconds = timeout;
        self
    }

    pub fn max_errors(mut self, max_errors: u64) -> Self {
        self.config.max_errors = max_errors;
        self
    }

    pub fn auto_recovery(mut self, enabled: bool) -> Self {
        self.config.auto_recovery = enabled;
        self
    }

    pub fn recovery_retry_interval(mut self, interval: u64) -> Self {
        self.config.recovery_retry_interval = interval;
        self
    }

    pub fn max_recovery_retries(mut self, max_retries: u64) -> Self {
        self.config.max_recovery_retries = max_retries;
        self
    }

    pub fn build(
        self,
        broadcast_queue: Arc<MultiqueueBroadcast>,
        router: Arc<MarketDataRouter>,
    ) -> ConsumerManager {
        ConsumerManager::new(broadcast_queue, router, self.config)
    }
}

impl Default for ConsumerManagerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::super::market_data_router::MarketDataRouterBuilder;
    use super::super::multiqueue_broadcast::BroadcastQueueBuilder;
    use super::*;

    #[test]
    fn test_consumer_manager_basic() {
        let broadcast_queue =
            Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        let router = Arc::new(
            MarketDataRouterBuilder::new()
                .broadcast_queue(broadcast_queue.clone())
                .default_rules(false)
                .build()
                .unwrap(),
        );

        let manager = ConsumerManagerBuilder::new()
            .heartbeat_interval(10)
            .timeout_seconds(30)
            .max_errors(5)
            .build(broadcast_queue, router);

        // 注册消费者
        let consumer_info = ConsumerInfo {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            subscribed_symbols: vec!["BTC/USD".to_string()],
            subscribed_message_types: vec!["OrderBookUpdate".to_string()],
            created_at: Instant::now(),
            last_activity: None,
        };

        assert!(manager.register_consumer(consumer_info).is_ok());

        // 更新心跳
        assert!(manager.update_heartbeat("test_consumer").is_ok());

        // 获取健康信息
        let health = manager.get_consumer_health("test_consumer");
        assert!(health.is_some());
        assert_eq!(health.unwrap().status, ConsumerStatus::Active);

        // 注销消费者
        assert!(manager.unregister_consumer("test_consumer").is_ok());
    }

    #[test]
    fn test_consumer_error_handling() {
        let broadcast_queue =
            Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        let router = Arc::new(
            MarketDataRouterBuilder::new()
                .broadcast_queue(broadcast_queue.clone())
                .default_rules(false)
                .build()
                .unwrap(),
        );

        let manager = ConsumerManagerBuilder::new()
            .max_errors(3)
            .auto_recovery(false)
            .build(broadcast_queue, router);

        // 注册消费者
        let consumer_info = ConsumerInfo {
            consumer_id: "test_consumer".to_string(),
            consumer_type: ConsumerType::TradingStrategy,
            subscribed_symbols: vec!["BTC/USD".to_string()],
            subscribed_message_types: vec!["OrderBookUpdate".to_string()],
            created_at: Instant::now(),
            last_activity: None,
        };

        manager.register_consumer(consumer_info).unwrap();

        // 记录错误
        for i in 0..3 {
            manager.record_error("test_consumer", format!("Error {}", i));
        }

        // 检查状态
        let health = manager.get_consumer_health("test_consumer").unwrap();
        assert_eq!(health.status, ConsumerStatus::Error);
        assert_eq!(health.error_count, 3);
    }

    #[test]
    fn test_consumer_stats() {
        let broadcast_queue =
            Arc::new(BroadcastQueueBuilder::new().capacity(1024).build().unwrap());

        let router = Arc::new(
            MarketDataRouterBuilder::new()
                .broadcast_queue(broadcast_queue.clone())
                .default_rules(false)
                .build()
                .unwrap(),
        );

        let manager = ConsumerManagerBuilder::new().build(broadcast_queue, router);

        // 注册多个消费者
        for i in 0..3 {
            let consumer_info = ConsumerInfo {
                consumer_id: format!("consumer_{}", i),
                consumer_type: ConsumerType::TradingStrategy,
                subscribed_symbols: vec!["BTC/USD".to_string()],
                subscribed_message_types: vec!["OrderBookUpdate".to_string()],
                created_at: Instant::now(),
                last_activity: None,
            };
            manager.register_consumer(consumer_info).unwrap();
        }

        // 记录一些错误
        manager.record_error("consumer_0", "Test error".to_string());

        // 检查统计信息
        assert_eq!(manager.get_active_consumer_count(), 2);
        assert_eq!(manager.get_error_consumer_count(), 1);
    }
}
