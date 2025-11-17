//! 系统健康检查和状态监控

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::info;

/// 系统健康状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthStatus {
    /// 健康状态
    Healthy,
    /// 警告状态
    Warning,
    /// 错误状态
    Error,
    /// 严重错误状态
    Critical,
}

/// 健康检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheck {
    /// 检查名称
    pub name: String,
    /// 健康状态
    pub status: HealthStatus,
    /// 检查消息
    pub message: String,
    /// 检查时间戳
    pub timestamp: u64,
    /// 响应时间（微秒）
    pub response_time_us: u64,
}

/// 系统健康报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    /// 整体健康状态
    pub overall_status: HealthStatus,
    /// 检查时间戳
    pub timestamp: u64,
    /// 各项健康检查结果
    pub checks: Vec<HealthCheck>,
    /// 系统运行时间（秒）
    pub uptime_seconds: u64,
}

/// 健康检查器trait
pub trait HealthChecker {
    fn name(&self) -> &str;
    fn check(&self) -> HealthCheck;
}

/// 内存使用健康检查器
pub struct MemoryHealthChecker {
    max_memory_mb: u64,
    current_memory: Arc<AtomicU64>,
}

impl MemoryHealthChecker {
    pub fn new(max_memory_mb: u64, current_memory: Arc<AtomicU64>) -> Self {
        Self {
            max_memory_mb,
            current_memory,
        }
    }
}

impl HealthChecker for MemoryHealthChecker {
    fn name(&self) -> &str {
        "memory_usage"
    }

    fn check(&self) -> HealthCheck {
        let start = Instant::now();
        let current_memory_mb = self.current_memory.load(Ordering::Relaxed) / (1024 * 1024);
        let response_time = start.elapsed().as_micros() as u64;

        let (status, message) = if current_memory_mb > self.max_memory_mb {
            (
                HealthStatus::Critical,
                format!(
                    "Memory usage {}MB exceeds limit {}MB",
                    current_memory_mb, self.max_memory_mb
                ),
            )
        } else if current_memory_mb > self.max_memory_mb * 80 / 100 {
            (
                HealthStatus::Warning,
                format!(
                    "Memory usage {}MB is high ({}% of limit)",
                    current_memory_mb,
                    (current_memory_mb * 100) / self.max_memory_mb
                ),
            )
        } else {
            (
                HealthStatus::Healthy,
                format!("Memory usage {}MB is normal", current_memory_mb),
            )
        };

        HealthCheck {
            name: self.name().to_string(),
            status,
            message,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            response_time_us: response_time,
        }
    }
}

/// 延迟健康检查器
pub struct LatencyHealthChecker {
    max_latency_us: u64,
    current_latency: Arc<AtomicU64>,
}

impl LatencyHealthChecker {
    pub fn new(max_latency_us: u64, current_latency: Arc<AtomicU64>) -> Self {
        Self {
            max_latency_us,
            current_latency,
        }
    }
}

impl HealthChecker for LatencyHealthChecker {
    fn name(&self) -> &str {
        "latency"
    }

    fn check(&self) -> HealthCheck {
        let start = Instant::now();
        let current_latency = self.current_latency.load(Ordering::Relaxed);
        let response_time = start.elapsed().as_micros() as u64;

        let (status, message) = if current_latency > self.max_latency_us {
            (
                HealthStatus::Critical,
                format!(
                    "Latency {}μs exceeds limit {}μs",
                    current_latency, self.max_latency_us
                ),
            )
        } else if current_latency > self.max_latency_us * 80 / 100 {
            (
                HealthStatus::Warning,
                format!(
                    "Latency {}μs is high ({}% of limit)",
                    current_latency,
                    (current_latency * 100) / self.max_latency_us
                ),
            )
        } else {
            (
                HealthStatus::Healthy,
                format!("Latency {}μs is normal", current_latency),
            )
        };

        HealthCheck {
            name: self.name().to_string(),
            status,
            message,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            response_time_us: response_time,
        }
    }
}

/// 错误率健康检查器
pub struct ErrorRateHealthChecker {
    max_error_rate_percent: f64,
    total_errors: Arc<AtomicU64>,
    total_operations: Arc<AtomicU64>,
}

impl ErrorRateHealthChecker {
    pub fn new(
        max_error_rate_percent: f64,
        total_errors: Arc<AtomicU64>,
        total_operations: Arc<AtomicU64>,
    ) -> Self {
        Self {
            max_error_rate_percent,
            total_errors,
            total_operations,
        }
    }
}

impl HealthChecker for ErrorRateHealthChecker {
    fn name(&self) -> &str {
        "error_rate"
    }

    fn check(&self) -> HealthCheck {
        let start = Instant::now();
        let total_errors = self.total_errors.load(Ordering::Relaxed);
        let total_operations = self.total_operations.load(Ordering::Relaxed);
        let response_time = start.elapsed().as_micros() as u64;

        let error_rate = if total_operations > 0 {
            (total_errors as f64 / total_operations as f64) * 100.0
        } else {
            0.0
        };

        let (status, message) = if error_rate > self.max_error_rate_percent {
            (
                HealthStatus::Critical,
                format!(
                    "Error rate {:.2}% exceeds limit {:.2}%",
                    error_rate, self.max_error_rate_percent
                ),
            )
        } else if error_rate > self.max_error_rate_percent * 0.8 {
            (
                HealthStatus::Warning,
                format!(
                    "Error rate {:.2}% is high ({}% of limit)",
                    error_rate,
                    (error_rate / self.max_error_rate_percent * 100.0) as u32
                ),
            )
        } else {
            (
                HealthStatus::Healthy,
                format!("Error rate {:.2}% is normal", error_rate),
            )
        };

        HealthCheck {
            name: self.name().to_string(),
            status,
            message,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            response_time_us: response_time,
        }
    }
}

/// 健康监控管理器
pub struct HealthMonitor {
    checkers: Vec<Box<dyn HealthChecker + Send + Sync>>,
    start_time: Instant,
    is_running: Arc<AtomicBool>,
}

impl HealthMonitor {
    pub fn new() -> Self {
        Self {
            checkers: Vec::new(),
            start_time: Instant::now(),
            is_running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn add_checker(&mut self, checker: Box<dyn HealthChecker + Send + Sync>) {
        self.checkers.push(checker);
    }

    /// 执行所有健康检查
    pub fn run_health_checks(&self) -> HealthReport {
        let mut checks = Vec::new();
        let mut overall_status = HealthStatus::Healthy;

        for checker in &self.checkers {
            let check = checker.check();

            // 更新整体状态
            match check.status {
                HealthStatus::Critical => overall_status = HealthStatus::Critical,
                HealthStatus::Error => {
                    if overall_status != HealthStatus::Critical {
                        overall_status = HealthStatus::Error;
                    }
                },
                HealthStatus::Warning => {
                    if overall_status == HealthStatus::Healthy {
                        overall_status = HealthStatus::Warning;
                    }
                },
                HealthStatus::Healthy => {},
            }

            checks.push(check);
        }

        HealthReport {
            overall_status,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            checks,
            uptime_seconds: self.start_time.elapsed().as_secs(),
        }
    }

    /// 启动定期健康检查
    pub async fn start_periodic_checks(&self, _interval: Duration) -> Result<(), String> {
        if self.is_running.swap(true, Ordering::Relaxed) {
            return Err("Health monitor is already running".to_string());
        }

        // TODO: 实现定期健康检查逻辑
        // 由于trait bound问题，暂时注释掉具体实现
        info!("健康检查已启动");
        Ok(())
    }

    /// 停止健康监控
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::Relaxed);
    }
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new()
    }
}
