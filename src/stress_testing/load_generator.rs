//! 负载生成器
//! 
//! 提供高性能的负载生成功能，支持多种负载模式和场景

use std::sync::{Arc, Mutex, atomic::{AtomicU64, AtomicBool, Ordering}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::collections::HashMap;
use tokio::time::{sleep, interval};
use tokio::task::JoinHandle;
use serde::{Serialize, Deserialize};
use rand::Rng;

/// 负载生成器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadGeneratorConfig {
    /// 并发用户数
    pub concurrent_users: usize,
    /// 每用户操作频率 (操作/秒)
    pub operations_per_second: f64,
    /// 测试持续时间 (秒)
    pub duration_seconds: u64,
    /// 负载模式
    pub load_pattern: LoadPattern,
    /// 操作类型分布
    pub operation_distribution: OperationDistribution,
    /// 目标服务器地址
    pub target_url: String,
    /// 是否启用监控
    pub enable_monitoring: bool,
}

/// 负载模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoadPattern {
    /// 恒定负载
    Constant,
    /// 线性增长
    LinearGrowth { start_users: usize, end_users: usize },
    /// 阶梯增长
    StepGrowth { step_size: usize, step_duration: u64 },
    /// 突发负载
    BurstLoad { burst_duration: u64, burst_interval: u64 },
    /// 随机负载
    RandomLoad { min_users: usize, max_users: usize },
}

/// 操作类型分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationDistribution {
    /// 订单创建比例
    pub order_creation: f64,
    /// 订单查询比例
    pub order_query: f64,
    /// 交易查询比例
    pub trade_query: f64,
    /// 市场数据查询比例
    pub market_data_query: f64,
    /// 订单簿查询比例
    pub orderbook_query: f64,
}

impl Default for OperationDistribution {
    fn default() -> Self {
        Self {
            order_creation: 0.3,
            order_query: 0.2,
            trade_query: 0.2,
            market_data_query: 0.15,
            orderbook_query: 0.15,
        }
    }
}

/// 操作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperationType {
    /// 创建订单
    CreateOrder,
    /// 查询订单
    QueryOrder,
    /// 查询交易
    QueryTrade,
    /// 查询市场数据
    QueryMarketData,
    /// 查询订单簿
    QueryOrderbook,
}

/// 操作结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationResult {
    /// 操作类型
    pub operation_type: OperationType,
    /// 操作ID
    pub operation_id: String,
    /// 用户ID
    pub user_id: String,
    /// 开始时间
    pub start_time: u64,
    /// 结束时间
    pub end_time: u64,
    /// 响应时间 (毫秒)
    pub response_time_ms: u64,
    /// 是否成功
    pub success: bool,
    /// 错误信息
    pub error_message: Option<String>,
    /// 响应大小 (字节)
    pub response_size: usize,
}

/// 负载生成器统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadGeneratorStats {
    /// 总操作数
    pub total_operations: u64,
    /// 成功操作数
    pub successful_operations: u64,
    /// 失败操作数
    pub failed_operations: u64,
    /// 平均响应时间 (毫秒)
    pub average_response_time_ms: f64,
    /// 最小响应时间 (毫秒)
    pub min_response_time_ms: u64,
    /// 最大响应时间 (毫秒)
    pub max_response_time_ms: u64,
    /// 95% 响应时间 (毫秒)
    pub p95_response_time_ms: u64,
    /// 99% 响应时间 (毫秒)
    pub p99_response_time_ms: u64,
    /// 每秒操作数
    pub operations_per_second: f64,
    /// 错误率
    pub error_rate: f64,
    /// 当前并发用户数
    pub current_concurrent_users: usize,
    /// 测试开始时间
    pub test_start_time: u64,
    /// 测试结束时间
    pub test_end_time: Option<u64>,
}

/// 负载生成器
pub struct LoadGenerator {
    config: LoadGeneratorConfig,
    stats: Arc<Mutex<LoadGeneratorStats>>,
    operation_counter: AtomicU64,
    is_running: AtomicBool,
    handles: Vec<JoinHandle<()>>,
}

impl LoadGenerator {
    /// 创建新的负载生成器
    pub fn new(config: LoadGeneratorConfig) -> Self {
        let stats = LoadGeneratorStats {
            total_operations: 0,
            successful_operations: 0,
            failed_operations: 0,
            average_response_time_ms: 0.0,
            min_response_time_ms: u64::MAX,
            max_response_time_ms: 0,
            p95_response_time_ms: 0,
            p99_response_time_ms: 0,
            operations_per_second: 0.0,
            error_rate: 0.0,
            current_concurrent_users: 0,
            test_start_time: current_time_millis(),
            test_end_time: None,
        };

        Self {
            config,
            stats: Arc::new(Mutex::new(stats)),
            operation_counter: AtomicU64::new(0),
            is_running: AtomicBool::new(false),
            handles: Vec::new(),
        }
    }

    /// 启动负载生成器
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err("负载生成器已在运行".to_string());
        }

        self.is_running.store(true, Ordering::Relaxed);
        self.handles.clear();

        println!("🚀 启动负载生成器...");
        println!("📊 配置: {:?}", self.config);

        // 根据负载模式启动不同的负载生成任务
        match &self.config.load_pattern {
            LoadPattern::Constant => {
                self.start_constant_load().await?;
            }
            LoadPattern::LinearGrowth { start_users, end_users } => {
                self.start_linear_growth_load(*start_users, *end_users).await?;
            }
            LoadPattern::StepGrowth { step_size, step_duration } => {
                self.start_step_growth_load(*step_size, *step_duration).await?;
            }
            LoadPattern::BurstLoad { burst_duration, burst_interval } => {
                self.start_burst_load(*burst_duration, *burst_interval).await?;
            }
            LoadPattern::RandomLoad { min_users, max_users } => {
                self.start_random_load(*min_users, *max_users).await?;
            }
        }

        Ok(())
    }

    /// 停止负载生成器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err("负载生成器未在运行".to_string());
        }

        println!("🛑 停止负载生成器...");
        self.is_running.store(false, Ordering::Relaxed);

        // 等待所有任务完成
        for handle in self.handles.drain(..) {
            handle.abort();
        }

        // 更新测试结束时间
        if let Ok(mut stats) = self.stats.lock() {
            stats.test_end_time = Some(current_time_millis());
        }

        println!("✅ 负载生成器已停止");
        Ok(())
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> Result<LoadGeneratorStats, String> {
        self.stats.lock().map_err(|e| format!("获取统计信息失败: {}", e)).map(|s| s.clone())
    }

    /// 启动恒定负载
    async fn start_constant_load(&mut self) -> Result<(), String> {
        let duration = Duration::from_secs(self.config.duration_seconds);
        let start_time = Instant::now();

        // 创建并发用户任务
        for user_id in 0..self.config.concurrent_users {
            let config = self.config.clone();
            let stats = Arc::clone(&self.stats);
            let operation_counter = Arc::new(self.operation_counter.clone());
            let is_running = Arc::new(self.is_running.clone());

            let handle = tokio::spawn(async move {
                let mut interval = interval(Duration::from_millis(
                    (1000.0 / config.operations_per_second) as u64
                ));

                while is_running.load(Ordering::Relaxed) && start_time.elapsed() < duration {
                    interval.tick().await;
                    
                    let operation_id = operation_counter.fetch_add(1, Ordering::Relaxed);
                    let result = Self::execute_operation(
                        &config,
                        user_id,
                        operation_id,
                    ).await;

                    Self::update_stats(&stats, &result);
                }
            });

            self.handles.push(handle);
        }

        Ok(())
    }

    /// 启动线性增长负载
    async fn start_linear_growth_load(&mut self, start_users: usize, end_users: usize) -> Result<(), String> {
        let duration = Duration::from_secs(self.config.duration_seconds);
        let start_time = Instant::now();

        // 计算用户增长速率
        let user_growth_rate = (end_users - start_users) as f64 / self.config.duration_seconds as f64;
        let mut current_users = start_users;

        while self.is_running.load(Ordering::Relaxed) && start_time.elapsed() < duration {
            let elapsed = start_time.elapsed().as_secs() as f64;
            current_users = start_users + (elapsed * user_growth_rate) as usize;
            current_users = current_users.min(end_users);

            // 更新当前并发用户数
            if let Ok(mut stats) = self.stats.lock() {
                stats.current_concurrent_users = current_users;
            }

            // 创建用户任务
            for user_id in 0..current_users {
                let config = self.config.clone();
                let stats = Arc::clone(&self.stats);
                let operation_counter = Arc::new(self.operation_counter.clone());
                let is_running = Arc::new(self.is_running.clone());

                let handle = tokio::spawn(async move {
                    let mut interval = interval(Duration::from_millis(
                        (1000.0 / config.operations_per_second) as u64
                    ));

                    while is_running.load(Ordering::Relaxed) {
                        interval.tick().await;
                        
                        let operation_id = operation_counter.fetch_add(1, Ordering::Relaxed);
                        let result = Self::execute_operation(
                            &config,
                            user_id,
                            operation_id,
                        ).await;

                        Self::update_stats(&stats, &result);
                    }
                });

                self.handles.push(handle);
            }

            sleep(Duration::from_secs(1)).await;
        }

        Ok(())
    }

    /// 启动阶梯增长负载
    async fn start_step_growth_load(&mut self, step_size: usize, step_duration: u64) -> Result<(), String> {
        let total_duration = Duration::from_secs(self.config.duration_seconds);
        let step_duration = Duration::from_secs(step_duration);
        let start_time = Instant::now();

        let mut current_users = 0;
        let mut step_start = Instant::now();

        while self.is_running.load(Ordering::Relaxed) && start_time.elapsed() < total_duration {
            // 检查是否需要增加用户
            if step_start.elapsed() >= step_duration {
                current_users += step_size;
                current_users = current_users.min(self.config.concurrent_users);
                step_start = Instant::now();

                // 更新当前并发用户数
                if let Ok(mut stats) = self.stats.lock() {
                    stats.current_concurrent_users = current_users;
                }
            }

            // 创建用户任务
            for user_id in 0..current_users {
                let config = self.config.clone();
                let stats = Arc::clone(&self.stats);
                let operation_counter = Arc::new(self.operation_counter.clone());
                let is_running = Arc::new(self.is_running.clone());

                let handle = tokio::spawn(async move {
                    let mut interval = interval(Duration::from_millis(
                        (1000.0 / config.operations_per_second) as u64
                    ));

                    while is_running.load(Ordering::Relaxed) {
                        interval.tick().await;
                        
                        let operation_id = operation_counter.fetch_add(1, Ordering::Relaxed);
                        let result = Self::execute_operation(
                            &config,
                            user_id,
                            operation_id,
                        ).await;

                        Self::update_stats(&stats, &result);
                    }
                });

                self.handles.push(handle);
            }

            sleep(Duration::from_secs(1)).await;
        }

        Ok(())
    }

    /// 启动突发负载
    async fn start_burst_load(&mut self, burst_duration: u64, burst_interval: u64) -> Result<(), String> {
        let total_duration = Duration::from_secs(self.config.duration_seconds);
        let burst_duration = Duration::from_secs(burst_duration);
        let burst_interval = Duration::from_secs(burst_interval);
        let start_time = Instant::now();

        let mut last_burst = Instant::now();

        while self.is_running.load(Ordering::Relaxed) && start_time.elapsed() < total_duration {
            let now = Instant::now();
            
            // 检查是否在突发期间
            let is_burst = now.duration_since(last_burst) < burst_duration;
            
            if is_burst {
                // 突发期间使用最大并发用户数
                if let Ok(mut stats) = self.stats.lock() {
                    stats.current_concurrent_users = self.config.concurrent_users;
                }
            } else {
                // 非突发期间使用较少的并发用户数
                if let Ok(mut stats) = self.stats.lock() {
                    stats.current_concurrent_users = self.config.concurrent_users / 10;
                }
            }

            // 检查是否需要开始新的突发
            if now.duration_since(last_burst) >= burst_interval {
                last_burst = now;
            }

            // 创建用户任务
            let current_users = if is_burst {
                self.config.concurrent_users
            } else {
                self.config.concurrent_users / 10
            };

            for user_id in 0..current_users {
                let config = self.config.clone();
                let stats = Arc::clone(&self.stats);
                let operation_counter = Arc::new(self.operation_counter.clone());
                let is_running = Arc::new(self.is_running.clone());

                let handle = tokio::spawn(async move {
                    let mut interval = interval(Duration::from_millis(
                        (1000.0 / config.operations_per_second) as u64
                    ));

                    while is_running.load(Ordering::Relaxed) {
                        interval.tick().await;
                        
                        let operation_id = operation_counter.fetch_add(1, Ordering::Relaxed);
                        let result = Self::execute_operation(
                            &config,
                            user_id,
                            operation_id,
                        ).await;

                        Self::update_stats(&stats, &result);
                    }
                });

                self.handles.push(handle);
            }

            sleep(Duration::from_secs(1)).await;
        }

        Ok(())
    }

    /// 启动随机负载
    async fn start_random_load(&mut self, min_users: usize, max_users: usize) -> Result<(), String> {
        let duration = Duration::from_secs(self.config.duration_seconds);
        let start_time = Instant::now();
        let mut rng = rand::thread_rng();

        while self.is_running.load(Ordering::Relaxed) && start_time.elapsed() < duration {
            // 随机选择并发用户数
            let current_users = rng.gen_range(min_users..=max_users);
            
            // 更新当前并发用户数
            if let Ok(mut stats) = self.stats.lock() {
                stats.current_concurrent_users = current_users;
            }

            // 创建用户任务
            for user_id in 0..current_users {
                let config = self.config.clone();
                let stats = Arc::clone(&self.stats);
                let operation_counter = Arc::new(self.operation_counter.clone());
                let is_running = Arc::new(self.is_running.clone());

                let handle = tokio::spawn(async move {
                    let mut interval = interval(Duration::from_millis(
                        (1000.0 / config.operations_per_second) as u64
                    ));

                    while is_running.load(Ordering::Relaxed) {
                        interval.tick().await;
                        
                        let operation_id = operation_counter.fetch_add(1, Ordering::Relaxed);
                        let result = Self::execute_operation(
                            &config,
                            user_id,
                            operation_id,
                        ).await;

                        Self::update_stats(&stats, &result);
                    }
                });

                self.handles.push(handle);
            }

            sleep(Duration::from_secs(1)).await;
        }

        Ok(())
    }

    /// 执行操作
    async fn execute_operation(
        config: &LoadGeneratorConfig,
        user_id: usize,
        operation_id: u64,
    ) -> OperationResult {
        let start_time = current_time_millis();
        let operation_type = Self::select_operation_type(&config.operation_distribution);
        let user_id_str = format!("USER_{}", user_id);
        let operation_id_str = format!("OP_{}", operation_id);

        let result = match operation_type {
            OperationType::CreateOrder => {
                Self::create_order_operation(config, &user_id_str, &operation_id_str).await
            }
            OperationType::QueryOrder => {
                Self::query_order_operation(config, &user_id_str, &operation_id_str).await
            }
            OperationType::QueryTrade => {
                Self::query_trade_operation(config, &user_id_str, &operation_id_str).await
            }
            OperationType::QueryMarketData => {
                Self::query_market_data_operation(config, &user_id_str, &operation_id_str).await
            }
            OperationType::QueryOrderbook => {
                Self::query_orderbook_operation(config, &user_id_str, &operation_id_str).await
            }
        };

        let end_time = current_time_millis();
        let response_time = end_time - start_time;

        OperationResult {
            operation_type,
            operation_id: operation_id_str,
            user_id: user_id_str,
            start_time,
            end_time,
            response_time_ms: response_time,
            success: result.success,
            error_message: result.error_message,
            response_size: result.response_size,
        }
    }

    /// 选择操作类型
    fn select_operation_type(distribution: &OperationDistribution) -> OperationType {
        let mut rng = rand::thread_rng();
        let random = rng.gen::<f64>();

        if random < distribution.order_creation {
            OperationType::CreateOrder
        } else if random < distribution.order_creation + distribution.order_query {
            OperationType::QueryOrder
        } else if random < distribution.order_creation + distribution.order_query + distribution.trade_query {
            OperationType::QueryTrade
        } else if random < distribution.order_creation + distribution.order_query + distribution.trade_query + distribution.market_data_query {
            OperationType::QueryMarketData
        } else {
            OperationType::QueryOrderbook
        }
    }

    /// 创建订单操作
    async fn create_order_operation(
        config: &LoadGeneratorConfig,
        user_id: &str,
        operation_id: &str,
    ) -> OperationResult {
        // 模拟订单创建
        let order_data = serde_json::json!({
            "symbol": "BTCUSDT",
            "side": "BUY",
            "type": "LIMIT",
            "quantity": "1.0",
            "price": "50000.0",
            "timeInForce": "GTC"
        });

        let response_size = order_data.to_string().len();
        
        // 模拟网络延迟
        sleep(Duration::from_millis(rand::thread_rng().gen_range(1..=10))).await;

        OperationResult {
            operation_type: OperationType::CreateOrder,
            operation_id: operation_id.to_string(),
            user_id: user_id.to_string(),
            start_time: current_time_millis(),
            end_time: current_time_millis(),
            response_time_ms: 0,
            success: true,
            error_message: None,
            response_size,
        }
    }

    /// 查询订单操作
    async fn query_order_operation(
        config: &LoadGeneratorConfig,
        user_id: &str,
        operation_id: &str,
    ) -> OperationResult {
        // 模拟订单查询
        let response_size = 1024;
        
        // 模拟网络延迟
        sleep(Duration::from_millis(rand::thread_rng().gen_range(1..=5))).await;

        OperationResult {
            operation_type: OperationType::QueryOrder,
            operation_id: operation_id.to_string(),
            user_id: user_id.to_string(),
            start_time: current_time_millis(),
            end_time: current_time_millis(),
            response_time_ms: 0,
            success: true,
            error_message: None,
            response_size,
        }
    }

    /// 查询交易操作
    async fn query_trade_operation(
        config: &LoadGeneratorConfig,
        user_id: &str,
        operation_id: &str,
    ) -> OperationResult {
        // 模拟交易查询
        let response_size = 2048;
        
        // 模拟网络延迟
        sleep(Duration::from_millis(rand::thread_rng().gen_range(1..=3))).await;

        OperationResult {
            operation_type: OperationType::QueryTrade,
            operation_id: operation_id.to_string(),
            user_id: user_id.to_string(),
            start_time: current_time_millis(),
            end_time: current_time_millis(),
            response_time_ms: 0,
            success: true,
            error_message: None,
            response_size,
        }
    }

    /// 查询市场数据操作
    async fn query_market_data_operation(
        config: &LoadGeneratorConfig,
        user_id: &str,
        operation_id: &str,
    ) -> OperationResult {
        // 模拟市场数据查询
        let response_size = 512;
        
        // 模拟网络延迟
        sleep(Duration::from_millis(rand::thread_rng().gen_range(1..=2))).await;

        OperationResult {
            operation_type: OperationType::QueryMarketData,
            operation_id: operation_id.to_string(),
            user_id: user_id.to_string(),
            start_time: current_time_millis(),
            end_time: current_time_millis(),
            response_time_ms: 0,
            success: true,
            error_message: None,
            response_size,
        }
    }

    /// 查询订单簿操作
    async fn query_orderbook_operation(
        config: &LoadGeneratorConfig,
        user_id: &str,
        operation_id: &str,
    ) -> OperationResult {
        // 模拟订单簿查询
        let response_size = 4096;
        
        // 模拟网络延迟
        sleep(Duration::from_millis(rand::thread_rng().gen_range(1..=2))).await;

        OperationResult {
            operation_type: OperationType::QueryOrderbook,
            operation_id: operation_id.to_string(),
            user_id: user_id.to_string(),
            start_time: current_time_millis(),
            end_time: current_time_millis(),
            response_time_ms: 0,
            success: true,
            error_message: None,
            response_size,
        }
    }

    /// 更新统计信息
    fn update_stats(stats: &Arc<Mutex<LoadGeneratorStats>>, result: &OperationResult) {
        if let Ok(mut stats) = stats.lock() {
            stats.total_operations += 1;
            
            if result.success {
                stats.successful_operations += 1;
            } else {
                stats.failed_operations += 1;
            }

            // 更新响应时间统计
            stats.min_response_time_ms = stats.min_response_time_ms.min(result.response_time_ms);
            stats.max_response_time_ms = stats.max_response_time_ms.max(result.response_time_ms);
            
            // 计算平均响应时间
            let total_time = stats.average_response_time_ms * (stats.total_operations - 1) as f64;
            stats.average_response_time_ms = (total_time + result.response_time_ms as f64) / stats.total_operations as f64;
            
            // 计算错误率
            stats.error_rate = stats.failed_operations as f64 / stats.total_operations as f64;
            
            // 计算每秒操作数
            let elapsed = current_time_millis() - stats.test_start_time;
            if elapsed > 0 {
                stats.operations_per_second = stats.total_operations as f64 / (elapsed as f64 / 1000.0);
            }
        }
    }
}

/// 获取当前时间戳 (毫秒)
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_load_generator_creation() {
        let config = LoadGeneratorConfig {
            concurrent_users: 10,
            operations_per_second: 1.0,
            duration_seconds: 10,
            load_pattern: LoadPattern::Constant,
            operation_distribution: OperationDistribution::default(),
            target_url: "http://localhost:8080".to_string(),
            enable_monitoring: true,
        };

        let generator = LoadGenerator::new(config);
        assert_eq!(generator.operation_counter.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn test_operation_distribution() {
        let distribution = OperationDistribution::default();
        let mut counts = HashMap::new();

        for _ in 0..1000 {
            let op_type = LoadGenerator::select_operation_type(&distribution);
            *counts.entry(op_type).or_insert(0) += 1;
        }

        // 验证分布大致正确
        assert!(counts.get(&OperationType::CreateOrder).unwrap() > &200);
        assert!(counts.get(&OperationType::QueryOrder).unwrap() > &150);
    }
}
