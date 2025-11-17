//! 健康检查
//!
//! 实现系统健康检查和状态监控

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::info;

/// 健康检查配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckConfig {
    /// 是否启用健康检查
    pub enable_health_check: bool,
    /// 健康检查间隔（秒）
    pub check_interval_seconds: u64,
    /// 健康检查超时时间（秒）
    pub check_timeout_seconds: u64,
    /// 是否启用自动恢复
    pub enable_auto_recovery: bool,
    /// 恢复重试次数
    pub recovery_retry_count: u32,
    /// 恢复重试间隔（秒）
    pub recovery_retry_interval_seconds: u64,
    /// 是否启用健康检查缓存
    pub enable_health_cache: bool,
    /// 健康检查缓存时间（秒）
    pub health_cache_seconds: u64,
}

impl Default for HealthCheckConfig {
    fn default() -> Self {
        Self {
            enable_health_check: true,
            check_interval_seconds: 30,
            check_timeout_seconds: 10,
            enable_auto_recovery: true,
            recovery_retry_count: 3,
            recovery_retry_interval_seconds: 5,
            enable_health_cache: true,
            health_cache_seconds: 60,
        }
    }
}

/// 健康状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Unhealthy,
    Degraded,
    Unknown,
}

/// 健康检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub component: String,
    pub status: HealthStatus,
    pub message: String,
    pub timestamp: u64,
    pub response_time_ms: u64,
    pub error: Option<String>,
    pub metadata: HashMap<String, String>,
}

/// 系统健康状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealthStatus {
    pub overall_status: HealthStatus,
    pub timestamp: u64,
    pub components: Vec<HealthCheckResult>,
    pub uptime_seconds: u64,
    pub version: String,
    pub environment: String,
}

/// 健康检查统计信息
#[derive(Debug, Clone, Default)]
pub struct HealthCheckStats {
    pub total_checks: u64,
    pub successful_checks: u64,
    pub failed_checks: u64,
    pub avg_response_time_ms: u64,
    pub min_response_time_ms: u64,
    pub max_response_time_ms: u64,
    pub last_check_time: Option<u64>,
    pub last_successful_check_time: Option<u64>,
    pub last_failed_check_time: Option<u64>,
}

/// 健康检查器
pub struct HealthChecker {
    config: HealthCheckConfig,
    stats: HealthCheckStats,
    health_cache: HashMap<String, HealthCheckResult>,
    is_running: bool,
    start_time: Instant,
}

impl HealthChecker {
    /// 创建新的健康检查器
    pub fn new(config: HealthCheckConfig) -> Self {
        Self {
            config,
            stats: HealthCheckStats::default(),
            health_cache: HashMap::new(),
            is_running: false,
            start_time: Instant::now(),
        }
    }

    /// 启动健康检查器
    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Health checker is already running".to_string());
        }

        if !self.config.enable_health_check {
            return Err("Health check is disabled".to_string());
        }

        self.is_running = true;
        info!("健康检查器已启动");
        Ok(())
    }

    /// 执行健康检查
    pub async fn check_health(&mut self) -> Result<SystemHealthStatus, String> {
        if !self.is_running {
            return Err("Health checker is not running".to_string());
        }

        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 执行各种健康检查
        let mut components = Vec::new();

        // 检查系统资源
        components.push(self.check_system_resources().await);

        // 检查内存使用
        components.push(self.check_memory_usage().await);

        // 检查CPU使用
        components.push(self.check_cpu_usage().await);

        // 检查磁盘空间
        components.push(self.check_disk_space().await);

        // 检查网络连接
        components.push(self.check_network_connectivity().await);

        // 检查数据库连接
        components.push(self.check_database_connectivity().await);

        // 检查消息队列
        components.push(self.check_message_queue().await);

        // 检查缓存系统
        components.push(self.check_cache_system().await);

        // 检查存储系统
        components.push(self.check_storage_system().await);

        // 检查监控系统
        components.push(self.check_monitoring_system().await);

        // 确定整体健康状态
        let overall_status = self.determine_overall_status(&components);

        let response_time = start_time.elapsed().as_millis() as u64;
        let uptime = self.start_time.elapsed().as_secs();

        let system_health = SystemHealthStatus {
            overall_status: overall_status.clone(),
            timestamp,
            components,
            uptime_seconds: uptime,
            version: env!("CARGO_PKG_VERSION").to_string(),
            environment: "production".to_string(),
        };

        // 更新统计信息
        self.update_stats(start_time, overall_status == HealthStatus::Healthy);

        info!(
            "健康检查完成，整体状态: {:?}，响应时间: {}ms",
            overall_status, response_time
        );
        Ok(system_health)
    }

    /// 检查系统资源
    async fn check_system_resources(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的系统资源检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(10)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("available_memory".to_string(), "8GB".to_string());
        metadata.insert("available_cpu".to_string(), "4 cores".to_string());

        HealthCheckResult {
            component: "system_resources".to_string(),
            status: HealthStatus::Healthy,
            message: "System resources are available".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查内存使用
    async fn check_memory_usage(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的内存使用检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(5)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("memory_usage_percent".to_string(), "45%".to_string());
        metadata.insert("available_memory".to_string(), "4.4GB".to_string());

        HealthCheckResult {
            component: "memory_usage".to_string(),
            status: HealthStatus::Healthy,
            message: "Memory usage is within normal limits".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查CPU使用
    async fn check_cpu_usage(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的CPU使用检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(5)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("cpu_usage_percent".to_string(), "25%".to_string());
        metadata.insert("load_average".to_string(), "0.5".to_string());

        HealthCheckResult {
            component: "cpu_usage".to_string(),
            status: HealthStatus::Healthy,
            message: "CPU usage is within normal limits".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查磁盘空间
    async fn check_disk_space(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的磁盘空间检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(5)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("disk_usage_percent".to_string(), "60%".to_string());
        metadata.insert("available_space".to_string(), "400GB".to_string());

        HealthCheckResult {
            component: "disk_space".to_string(),
            status: HealthStatus::Healthy,
            message: "Disk space is sufficient".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查网络连接
    async fn check_network_connectivity(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的网络连接检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(20)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("network_latency_ms".to_string(), "5".to_string());
        metadata.insert("packet_loss_percent".to_string(), "0%".to_string());

        HealthCheckResult {
            component: "network_connectivity".to_string(),
            status: HealthStatus::Healthy,
            message: "Network connectivity is good".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查数据库连接
    async fn check_database_connectivity(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的数据库连接检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(15)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("connection_pool_size".to_string(), "10".to_string());
        metadata.insert("active_connections".to_string(), "5".to_string());

        HealthCheckResult {
            component: "database_connectivity".to_string(),
            status: HealthStatus::Healthy,
            message: "Database connection is healthy".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查消息队列
    async fn check_message_queue(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的消息队列检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(10)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("queue_length".to_string(), "100".to_string());
        metadata.insert("processing_rate".to_string(), "1000/sec".to_string());

        HealthCheckResult {
            component: "message_queue".to_string(),
            status: HealthStatus::Healthy,
            message: "Message queue is processing normally".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查缓存系统
    async fn check_cache_system(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的缓存系统检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(8)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("cache_hit_rate".to_string(), "95%".to_string());
        metadata.insert("cache_size".to_string(), "1GB".to_string());

        HealthCheckResult {
            component: "cache_system".to_string(),
            status: HealthStatus::Healthy,
            message: "Cache system is working properly".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查存储系统
    async fn check_storage_system(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的存储系统检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(12)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("storage_usage_percent".to_string(), "70%".to_string());
        metadata.insert("io_operations_per_second".to_string(), "1000".to_string());

        HealthCheckResult {
            component: "storage_system".to_string(),
            status: HealthStatus::Healthy,
            message: "Storage system is accessible".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 检查监控系统
    async fn check_monitoring_system(&self) -> HealthCheckResult {
        let start_time = Instant::now();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 这里应该实现实际的监控系统检查
        // 为了演示，我们模拟检查过程
        tokio::time::sleep(Duration::from_millis(6)).await;

        let response_time = start_time.elapsed().as_millis() as u64;
        let mut metadata = HashMap::new();
        metadata.insert("metrics_collected".to_string(), "1000".to_string());
        metadata.insert("alerts_active".to_string(), "0".to_string());

        HealthCheckResult {
            component: "monitoring_system".to_string(),
            status: HealthStatus::Healthy,
            message: "Monitoring system is collecting data".to_string(),
            timestamp,
            response_time_ms: response_time,
            error: None,
            metadata,
        }
    }

    /// 确定整体健康状态
    fn determine_overall_status(&self, components: &[HealthCheckResult]) -> HealthStatus {
        let mut healthy_count = 0;
        let mut unhealthy_count = 0;
        let mut degraded_count = 0;

        for component in components {
            match component.status {
                HealthStatus::Healthy => healthy_count += 1,
                HealthStatus::Unhealthy => unhealthy_count += 1,
                HealthStatus::Degraded => degraded_count += 1,
                HealthStatus::Unknown => {},
            }
        }

        if unhealthy_count > 0 {
            HealthStatus::Unhealthy
        } else if degraded_count > 0 {
            HealthStatus::Degraded
        } else if healthy_count == components.len() {
            HealthStatus::Healthy
        } else {
            HealthStatus::Unknown
        }
    }

    /// 更新统计信息
    fn update_stats(&mut self, start_time: Instant, success: bool) {
        let response_time = start_time.elapsed().as_millis() as u64;
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        self.stats.total_checks += 1;
        self.stats.last_check_time = Some(timestamp);

        if success {
            self.stats.successful_checks += 1;
            self.stats.last_successful_check_time = Some(timestamp);
        } else {
            self.stats.failed_checks += 1;
            self.stats.last_failed_check_time = Some(timestamp);
        }

        if self.stats.min_response_time_ms == 0 || response_time < self.stats.min_response_time_ms {
            self.stats.min_response_time_ms = response_time;
        }

        if response_time > self.stats.max_response_time_ms {
            self.stats.max_response_time_ms = response_time;
        }

        self.stats.avg_response_time_ms =
            (self.stats.avg_response_time_ms * (self.stats.total_checks - 1) + response_time)
                / self.stats.total_checks;
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> HealthCheckStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止健康检查器
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Health checker is not running".to_string());
        }

        self.is_running = false;
        info!("健康检查器已停止");
        Ok(())
    }
}

/// 健康检查器构建器
pub struct HealthCheckerBuilder {
    config: HealthCheckConfig,
}

impl HealthCheckerBuilder {
    pub fn new() -> Self {
        Self {
            config: HealthCheckConfig::default(),
        }
    }

    pub fn enable_health_check(mut self, enabled: bool) -> Self {
        self.config.enable_health_check = enabled;
        self
    }

    pub fn check_interval(mut self, interval: u64) -> Self {
        self.config.check_interval_seconds = interval;
        self
    }

    pub fn check_timeout(mut self, timeout: u64) -> Self {
        self.config.check_timeout_seconds = timeout;
        self
    }

    pub fn enable_auto_recovery(mut self, enabled: bool) -> Self {
        self.config.enable_auto_recovery = enabled;
        self
    }

    pub fn recovery_retry_count(mut self, count: u32) -> Self {
        self.config.recovery_retry_count = count;
        self
    }

    pub fn recovery_retry_interval(mut self, interval: u64) -> Self {
        self.config.recovery_retry_interval_seconds = interval;
        self
    }

    pub fn enable_health_cache(mut self, enabled: bool) -> Self {
        self.config.enable_health_cache = enabled;
        self
    }

    pub fn health_cache_seconds(mut self, seconds: u64) -> Self {
        self.config.health_cache_seconds = seconds;
        self
    }

    pub fn build(self) -> HealthChecker {
        HealthChecker::new(self.config)
    }
}

impl Default for HealthCheckerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_checker_creation() {
        let checker = HealthCheckerBuilder::new()
            .enable_health_check(true)
            .check_interval(30)
            .check_timeout(10)
            .build();

        assert!(!checker.is_running());
        assert_eq!(checker.get_stats().total_checks, 0);
    }

    #[tokio::test]
    async fn test_health_check_operations() {
        let mut checker = HealthCheckerBuilder::new()
            .enable_health_check(true)
            .build();

        checker.start().unwrap();

        let result = checker.check_health().await;
        assert!(result.is_ok());

        let system_health = result.unwrap();
        assert_eq!(system_health.overall_status, HealthStatus::Healthy);
        assert!(!system_health.components.is_empty());

        let stats = checker.get_stats();
        assert_eq!(stats.total_checks, 1);
        assert_eq!(stats.successful_checks, 1);

        checker.stop().unwrap();
    }

    #[tokio::test]
    async fn test_health_check_components() {
        let mut checker = HealthCheckerBuilder::new()
            .enable_health_check(true)
            .build();

        checker.start().unwrap();

        let result = checker.check_health().await.unwrap();

        // 检查各种组件
        let component_names: Vec<&str> = result
            .components
            .iter()
            .map(|c| c.component.as_str())
            .collect();
        assert!(component_names.contains(&"system_resources"));
        assert!(component_names.contains(&"memory_usage"));
        assert!(component_names.contains(&"cpu_usage"));
        assert!(component_names.contains(&"disk_space"));
        assert!(component_names.contains(&"network_connectivity"));
        assert!(component_names.contains(&"database_connectivity"));
        assert!(component_names.contains(&"message_queue"));
        assert!(component_names.contains(&"cache_system"));
        assert!(component_names.contains(&"storage_system"));
        assert!(component_names.contains(&"monitoring_system"));

        checker.stop().unwrap();
    }

    #[tokio::test]
    async fn test_health_check_stats() {
        let mut checker = HealthCheckerBuilder::new()
            .enable_health_check(true)
            .build();

        checker.start().unwrap();

        // 执行多次健康检查
        for _ in 0..3 {
            checker.check_health().await.unwrap();
        }

        let stats = checker.get_stats();
        assert_eq!(stats.total_checks, 3);
        assert_eq!(stats.successful_checks, 3);
        assert!(stats.avg_response_time_ms > 0);
        assert!(stats.min_response_time_ms > 0);
        assert!(stats.max_response_time_ms > 0);

        checker.stop().unwrap();
    }
}
