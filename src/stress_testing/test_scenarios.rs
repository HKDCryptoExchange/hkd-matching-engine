//! 压力测试场景
//! 
//! 定义各种压力测试场景，包括高并发、长时间运行、资源耗尽等场景

use std::sync::{Arc, Mutex, atomic::{AtomicU64, AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::{sleep, interval};
use tokio::task::JoinHandle;
use serde::{Serialize, Deserialize};
use rand::Rng;

use crate::stress_testing::{
    LoadGenerator, LoadGeneratorConfig, LoadPattern, OperationDistribution,
    StressMonitor, StressMonitorConfig, AlertThresholds,
    FaultInjector, FaultInjectorConfig, FaultDistribution, SeverityDistribution, TargetComponent,
};

/// 测试场景配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestScenarioConfig {
    /// 场景名称
    pub scenario_name: String,
    /// 场景描述
    pub scenario_description: String,
    /// 场景类型
    pub scenario_type: ScenarioType,
    /// 负载生成器配置
    pub load_generator_config: LoadGeneratorConfig,
    /// 监控配置
    pub monitor_config: StressMonitorConfig,
    /// 故障注入配置
    pub fault_injector_config: Option<FaultInjectorConfig>,
    /// 场景持续时间 (秒)
    pub duration_seconds: u64,
    /// 预热时间 (秒)
    pub warmup_seconds: u64,
    /// 冷却时间 (秒)
    pub cooldown_seconds: u64,
    /// 成功标准
    pub success_criteria: SuccessCriteria,
}

/// 场景类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScenarioType {
    /// 高并发用户场景
    HighConcurrencyUsers,
    /// 订单洪峰场景
    OrderFlood,
    /// 长时间运行场景
    LongRunning,
    /// 资源耗尽场景
    ResourceExhaustion,
    /// 网络延迟场景
    NetworkLatency,
    /// 故障恢复场景
    FaultRecovery,
    /// 混合场景
    MixedScenario,
}

/// 成功标准
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessCriteria {
    /// 最大错误率 (%)
    pub max_error_rate: f64,
    /// 最大响应时间 (毫秒)
    pub max_response_time_ms: u64,
    /// 最小吞吐量 (操作/秒)
    pub min_throughput: f64,
    /// 最大CPU使用率 (%)
    pub max_cpu_usage: f64,
    /// 最大内存使用率 (%)
    pub max_memory_usage: f64,
    /// 最大恢复时间 (秒)
    pub max_recovery_time_seconds: u64,
}

impl Default for SuccessCriteria {
    fn default() -> Self {
        Self {
            max_error_rate: 1.0,
            max_response_time_ms: 5000,
            min_throughput: 100.0,
            max_cpu_usage: 90.0,
            max_memory_usage: 85.0,
            max_recovery_time_seconds: 60,
        }
    }
}

/// 测试场景结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestScenarioResult {
    /// 场景名称
    pub scenario_name: String,
    /// 测试开始时间
    pub start_time: u64,
    /// 测试结束时间
    pub end_time: u64,
    /// 测试持续时间 (秒)
    pub duration_seconds: u64,
    /// 是否通过
    pub passed: bool,
    /// 成功标准检查结果
    pub criteria_results: Vec<CriteriaResult>,
    /// 负载生成器统计
    pub load_generator_stats: Option<serde_json::Value>,
    /// 监控数据
    pub monitoring_data: Option<serde_json::Value>,
    /// 故障注入数据
    pub fault_injection_data: Option<serde_json::Value>,
    /// 错误信息
    pub error_message: Option<String>,
}

/// 成功标准检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriteriaResult {
    /// 标准名称
    pub criteria_name: String,
    /// 是否通过
    pub passed: bool,
    /// 实际值
    pub actual_value: f64,
    /// 期望值
    pub expected_value: f64,
    /// 检查结果描述
    pub description: String,
}

/// 测试场景执行器
pub struct TestScenarioExecutor {
    config: TestScenarioConfig,
    load_generator: Option<LoadGenerator>,
    stress_monitor: Option<StressMonitor>,
    fault_injector: Option<FaultInjector>,
    is_running: AtomicBool,
    execution_handle: Option<JoinHandle<TestScenarioResult>>,
}

impl TestScenarioExecutor {
    /// 创建新的测试场景执行器
    pub fn new(config: TestScenarioConfig) -> Self {
        Self {
            config,
            load_generator: None,
            stress_monitor: None,
            fault_injector: None,
            is_running: AtomicBool::new(false),
            execution_handle: None,
        }
    }

    /// 执行测试场景
    pub async fn execute(&mut self) -> Result<TestScenarioResult, String> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err("测试场景已在运行".to_string());
        }

        self.is_running.store(true, Ordering::Relaxed);

        println!("🚀 开始执行测试场景: {}", self.config.scenario_name);
        println!("📋 场景描述: {}", self.config.scenario_description);
        println!("⏱️  持续时间: {} 秒", self.config.duration_seconds);

        let start_time = current_time_millis();
        let mut result = TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time,
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: None,
            monitoring_data: None,
            fault_injection_data: None,
            error_message: None,
        };

        // 执行测试场景
        match self.config.scenario_type {
            ScenarioType::HighConcurrencyUsers => {
                result = self.execute_high_concurrency_scenario().await?;
            }
            ScenarioType::OrderFlood => {
                result = self.execute_order_flood_scenario().await?;
            }
            ScenarioType::LongRunning => {
                result = self.execute_long_running_scenario().await?;
            }
            ScenarioType::ResourceExhaustion => {
                result = self.execute_resource_exhaustion_scenario().await?;
            }
            ScenarioType::NetworkLatency => {
                result = self.execute_network_latency_scenario().await?;
            }
            ScenarioType::FaultRecovery => {
                result = self.execute_fault_recovery_scenario().await?;
            }
            ScenarioType::MixedScenario => {
                result = self.execute_mixed_scenario().await?;
            }
        }

        result.end_time = current_time_millis();
        result.duration_seconds = (result.end_time - result.start_time) / 1000;

        // 检查成功标准
        result.criteria_results = self.check_success_criteria(&result).await;
        result.passed = result.criteria_results.iter().all(|r| r.passed);

        self.is_running.store(false, Ordering::Relaxed);

        println!("✅ 测试场景执行完成: {}", self.config.scenario_name);
        println!("📊 测试结果: {}", if result.passed { "通过" } else { "失败" });

        Ok(result)
    }

    /// 执行高并发用户场景
    async fn execute_high_concurrency_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("👥 执行高并发用户场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 预热阶段
        if self.config.warmup_seconds > 0 {
            println!("🔥 预热阶段: {} 秒", self.config.warmup_seconds);
            sleep(Duration::from_secs(self.config.warmup_seconds)).await;
        }

        // 执行阶段
        println!("⚡ 执行阶段: {} 秒", self.config.duration_seconds);
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 冷却阶段
        if self.config.cooldown_seconds > 0 {
            println!("❄️  冷却阶段: {} 秒", self.config.cooldown_seconds);
            sleep(Duration::from_secs(self.config.cooldown_seconds)).await;
        }

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行订单洪峰场景
    async fn execute_order_flood_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("🌊 执行订单洪峰场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行长时间运行场景
    async fn execute_long_running_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("⏰ 执行长时间运行场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行资源耗尽场景
    async fn execute_resource_exhaustion_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("💥 执行资源耗尽场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行网络延迟场景
    async fn execute_network_latency_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("🌐 执行网络延迟场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行故障恢复场景
    async fn execute_fault_recovery_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("🔧 执行故障恢复场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 创建故障注入器
        let mut fault_injector = if let Some(config) = &self.config.fault_injector_config {
            let mut injector = FaultInjector::new(config.clone());
            injector.start().await?;
            Some(injector)
        } else {
            None
        };

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;
        if let Some(mut injector) = fault_injector {
            injector.stop().await?;
        }

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 执行混合场景
    async fn execute_mixed_scenario(&mut self) -> Result<TestScenarioResult, String> {
        println!("🎭 执行混合场景...");

        // 创建负载生成器
        let mut load_generator = LoadGenerator::new(self.config.load_generator_config.clone());
        load_generator.start().await?;

        // 创建监控器
        let mut stress_monitor = StressMonitor::new(self.config.monitor_config.clone());
        stress_monitor.start().await?;

        // 创建故障注入器
        let mut fault_injector = if let Some(config) = &self.config.fault_injector_config {
            let mut injector = FaultInjector::new(config.clone());
            injector.start().await?;
            Some(injector)
        } else {
            None
        };

        // 执行阶段
        sleep(Duration::from_secs(self.config.duration_seconds)).await;

        // 停止服务
        load_generator.stop().await?;
        stress_monitor.stop().await?;
        if let Some(mut injector) = fault_injector {
            injector.stop().await?;
        }

        // 收集结果
        let load_stats = load_generator.get_stats()?;
        let monitoring_data = stress_monitor.get_monitoring_data()?;

        Ok(TestScenarioResult {
            scenario_name: self.config.scenario_name.clone(),
            start_time: current_time_millis(),
            end_time: 0,
            duration_seconds: 0,
            passed: false,
            criteria_results: Vec::new(),
            load_generator_stats: Some(serde_json::to_value(load_stats).unwrap()),
            monitoring_data: Some(serde_json::to_value(monitoring_data).unwrap()),
            fault_injection_data: None,
            error_message: None,
        })
    }

    /// 检查成功标准
    async fn check_success_criteria(&self, result: &TestScenarioResult) -> Vec<CriteriaResult> {
        let mut criteria_results = Vec::new();

        // 检查错误率
        if let Some(stats) = &result.load_generator_stats {
            if let Some(error_rate) = stats.get("error_rate").and_then(|v| v.as_f64()) {
                let passed = error_rate <= self.config.success_criteria.max_error_rate;
                criteria_results.push(CriteriaResult {
                    criteria_name: "错误率".to_string(),
                    passed,
                    actual_value: error_rate,
                    expected_value: self.config.success_criteria.max_error_rate,
                    description: format!("错误率: {:.2}% (期望: ≤{:.2}%)", 
                                       error_rate, self.config.success_criteria.max_error_rate),
                });
            }
        }

        // 检查响应时间
        if let Some(stats) = &result.load_generator_stats {
            if let Some(avg_response_time) = stats.get("average_response_time_ms").and_then(|v| v.as_f64()) {
                let passed = avg_response_time <= self.config.success_criteria.max_response_time_ms as f64;
                criteria_results.push(CriteriaResult {
                    criteria_name: "平均响应时间".to_string(),
                    passed,
                    actual_value: avg_response_time,
                    expected_value: self.config.success_criteria.max_response_time_ms as f64,
                    description: format!("平均响应时间: {:.2}ms (期望: ≤{}ms)", 
                                       avg_response_time, self.config.success_criteria.max_response_time_ms),
                });
            }
        }

        // 检查吞吐量
        if let Some(stats) = &result.load_generator_stats {
            if let Some(throughput) = stats.get("operations_per_second").and_then(|v| v.as_f64()) {
                let passed = throughput >= self.config.success_criteria.min_throughput;
                criteria_results.push(CriteriaResult {
                    criteria_name: "吞吐量".to_string(),
                    passed,
                    actual_value: throughput,
                    expected_value: self.config.success_criteria.min_throughput,
                    description: format!("吞吐量: {:.2} ops/s (期望: ≥{:.2} ops/s)", 
                                       throughput, self.config.success_criteria.min_throughput),
                });
            }
        }

        criteria_results
    }

    /// 停止测试场景
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err("测试场景未在运行".to_string());
        }

        self.is_running.store(false, Ordering::Relaxed);

        if let Some(handle) = self.execution_handle.take() {
            handle.abort();
        }

        println!("✅ 测试场景已停止");
        Ok(())
    }
}

/// 创建高并发用户场景配置
pub fn create_high_concurrency_scenario() -> TestScenarioConfig {
    TestScenarioConfig {
        scenario_name: "高并发用户场景".to_string(),
        scenario_description: "模拟大量用户同时进行交易操作".to_string(),
        scenario_type: ScenarioType::HighConcurrencyUsers,
        load_generator_config: LoadGeneratorConfig {
            concurrent_users: 1000,
            operations_per_second: 10.0,
            duration_seconds: 300,
            load_pattern: LoadPattern::LinearGrowth { start_users: 100, end_users: 1000 },
            operation_distribution: OperationDistribution::default(),
            target_url: "http://localhost:8080".to_string(),
            enable_monitoring: true,
        },
        monitor_config: StressMonitorConfig {
            monitoring_interval: 5,
            enable_system_monitoring: true,
            enable_application_monitoring: true,
            enable_business_monitoring: true,
            alert_thresholds: AlertThresholds::default(),
            data_retention_hours: 24,
        },
        fault_injector_config: None,
        duration_seconds: 300,
        warmup_seconds: 30,
        cooldown_seconds: 30,
        success_criteria: SuccessCriteria::default(),
    }
}

/// 创建订单洪峰场景配置
pub fn create_order_flood_scenario() -> TestScenarioConfig {
    TestScenarioConfig {
        scenario_name: "订单洪峰场景".to_string(),
        scenario_description: "模拟市场剧烈波动时的订单洪峰".to_string(),
        scenario_type: ScenarioType::OrderFlood,
        load_generator_config: LoadGeneratorConfig {
            concurrent_users: 500,
            operations_per_second: 100.0,
            duration_seconds: 600,
            load_pattern: LoadPattern::BurstLoad { burst_duration: 60, burst_interval: 120 },
            operation_distribution: OperationDistribution {
                order_creation: 0.8,
                order_query: 0.1,
                trade_query: 0.05,
                market_data_query: 0.03,
                orderbook_query: 0.02,
            },
            target_url: "http://localhost:8080".to_string(),
            enable_monitoring: true,
        },
        monitor_config: StressMonitorConfig {
            monitoring_interval: 1,
            enable_system_monitoring: true,
            enable_application_monitoring: true,
            enable_business_monitoring: true,
            alert_thresholds: AlertThresholds::default(),
            data_retention_hours: 24,
        },
        fault_injector_config: None,
        duration_seconds: 600,
        warmup_seconds: 60,
        cooldown_seconds: 60,
        success_criteria: SuccessCriteria::default(),
    }
}

/// 创建长时间运行场景配置
pub fn create_long_running_scenario() -> TestScenarioConfig {
    TestScenarioConfig {
        scenario_name: "长时间运行场景".to_string(),
        scenario_description: "系统在持续高负载下长时间运行".to_string(),
        scenario_type: ScenarioType::LongRunning,
        load_generator_config: LoadGeneratorConfig {
            concurrent_users: 200,
            operations_per_second: 5.0,
            duration_seconds: 86400, // 24小时
            load_pattern: LoadPattern::Constant,
            operation_distribution: OperationDistribution::default(),
            target_url: "http://localhost:8080".to_string(),
            enable_monitoring: true,
        },
        monitor_config: StressMonitorConfig {
            monitoring_interval: 60,
            enable_system_monitoring: true,
            enable_application_monitoring: true,
            enable_business_monitoring: true,
            alert_thresholds: AlertThresholds::default(),
            data_retention_hours: 48,
        },
        fault_injector_config: None,
        duration_seconds: 86400,
        warmup_seconds: 300,
        cooldown_seconds: 300,
        success_criteria: SuccessCriteria::default(),
    }
}

/// 创建故障恢复场景配置
pub fn create_fault_recovery_scenario() -> TestScenarioConfig {
    TestScenarioConfig {
        scenario_name: "故障恢复场景".to_string(),
        scenario_description: "测试系统在故障情况下的表现和恢复能力".to_string(),
        scenario_type: ScenarioType::FaultRecovery,
        load_generator_config: LoadGeneratorConfig {
            concurrent_users: 100,
            operations_per_second: 20.0,
            duration_seconds: 1800,
            load_pattern: LoadPattern::Constant,
            operation_distribution: OperationDistribution::default(),
            target_url: "http://localhost:8080".to_string(),
            enable_monitoring: true,
        },
        monitor_config: StressMonitorConfig {
            monitoring_interval: 5,
            enable_system_monitoring: true,
            enable_application_monitoring: true,
            enable_business_monitoring: true,
            alert_thresholds: AlertThresholds::default(),
            data_retention_hours: 24,
        },
        fault_injector_config: Some(FaultInjectorConfig {
            enabled: true,
            injection_interval: 300,
            fault_duration: 60,
            fault_distribution: FaultDistribution::default(),
            severity_distribution: SeverityDistribution::default(),
            target_components: vec![
                TargetComponent::OrderProcessingService,
                TargetComponent::MatchingEngine,
                TargetComponent::Database,
            ],
        }),
        duration_seconds: 1800,
        warmup_seconds: 60,
        cooldown_seconds: 60,
        success_criteria: SuccessCriteria::default(),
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
    async fn test_scenario_executor_creation() {
        let config = create_high_concurrency_scenario();
        let executor = TestScenarioExecutor::new(config);
        assert!(!executor.is_running.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn test_scenario_config_creation() {
        let config = create_high_concurrency_scenario();
        assert_eq!(config.scenario_name, "高并发用户场景");
        assert_eq!(config.scenario_type, ScenarioType::HighConcurrencyUsers);
    }

    #[tokio::test]
    async fn test_success_criteria() {
        let criteria = SuccessCriteria::default();
        assert_eq!(criteria.max_error_rate, 1.0);
        assert_eq!(criteria.max_response_time_ms, 5000);
        assert_eq!(criteria.min_throughput, 100.0);
    }
}
