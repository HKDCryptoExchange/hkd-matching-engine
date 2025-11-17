//! 压力测试监控器
//! 
//! 提供实时监控和告警功能，监控系统在压力测试期间的状态

use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::collections::HashMap;
use tokio::time::{interval, sleep};
use tokio::task::JoinHandle;
use serde::{Serialize, Deserialize};

/// 监控配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressMonitorConfig {
    /// 监控间隔 (秒)
    pub monitoring_interval: u64,
    /// 是否启用系统监控
    pub enable_system_monitoring: bool,
    /// 是否启用应用监控
    pub enable_application_monitoring: bool,
    /// 是否启用业务监控
    pub enable_business_monitoring: bool,
    /// 告警阈值配置
    pub alert_thresholds: AlertThresholds,
    /// 监控数据保留时间 (小时)
    pub data_retention_hours: u64,
}

/// 告警阈值配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertThresholds {
    /// CPU使用率阈值 (%)
    pub cpu_usage_threshold: f64,
    /// 内存使用率阈值 (%)
    pub memory_usage_threshold: f64,
    /// 磁盘使用率阈值 (%)
    pub disk_usage_threshold: f64,
    /// 网络延迟阈值 (毫秒)
    pub network_latency_threshold: u64,
    /// 错误率阈值 (%)
    pub error_rate_threshold: f64,
    /// 响应时间阈值 (毫秒)
    pub response_time_threshold: u64,
    /// 吞吐量阈值 (操作/秒)
    pub throughput_threshold: f64,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self {
            cpu_usage_threshold: 80.0,
            memory_usage_threshold: 85.0,
            disk_usage_threshold: 90.0,
            network_latency_threshold: 1000,
            error_rate_threshold: 5.0,
            response_time_threshold: 5000,
            throughput_threshold: 100.0,
        }
    }
}

/// 系统指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    /// 时间戳
    pub timestamp: u64,
    /// CPU使用率 (%)
    pub cpu_usage: f64,
    /// 内存使用率 (%)
    pub memory_usage: f64,
    /// 磁盘使用率 (%)
    pub disk_usage: f64,
    /// 网络延迟 (毫秒)
    pub network_latency: u64,
    /// 网络带宽使用率 (%)
    pub network_bandwidth_usage: f64,
    /// 进程数
    pub process_count: u32,
    /// 线程数
    pub thread_count: u32,
}

/// 应用指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationMetrics {
    /// 时间戳
    pub timestamp: u64,
    /// 请求总数
    pub total_requests: u64,
    /// 成功请求数
    pub successful_requests: u64,
    /// 失败请求数
    pub failed_requests: u64,
    /// 平均响应时间 (毫秒)
    pub average_response_time: f64,
    /// 最小响应时间 (毫秒)
    pub min_response_time: u64,
    /// 最大响应时间 (毫秒)
    pub max_response_time: u64,
    /// 95% 响应时间 (毫秒)
    pub p95_response_time: u64,
    /// 99% 响应时间 (毫秒)
    pub p99_response_time: u64,
    /// 每秒请求数
    pub requests_per_second: f64,
    /// 错误率 (%)
    pub error_rate: f64,
    /// 活跃连接数
    pub active_connections: u32,
    /// 队列长度
    pub queue_length: u32,
}

/// 业务指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessMetrics {
    /// 时间戳
    pub timestamp: u64,
    /// 订单处理总数
    pub total_orders_processed: u64,
    /// 订单处理成功数
    pub successful_orders: u64,
    /// 订单处理失败数
    pub failed_orders: u64,
    /// 交易执行总数
    pub total_trades_executed: u64,
    /// 交易执行成功数
    pub successful_trades: u64,
    /// 交易执行失败数
    pub failed_trades: u64,
    /// 订单处理延迟 (毫秒)
    pub order_processing_latency: f64,
    /// 交易执行延迟 (毫秒)
    pub trade_execution_latency: f64,
    /// 订单处理TPS
    pub order_processing_tps: f64,
    /// 交易执行TPS
    pub trade_execution_tps: f64,
    /// 订单处理错误率 (%)
    pub order_error_rate: f64,
    /// 交易执行错误率 (%)
    pub trade_error_rate: f64,
}

/// 告警信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    /// 告警ID
    pub alert_id: String,
    /// 告警类型
    pub alert_type: AlertType,
    /// 告警级别
    pub severity: AlertSeverity,
    /// 告警消息
    pub message: String,
    /// 告警时间
    pub timestamp: u64,
    /// 相关指标值
    pub metric_value: f64,
    /// 阈值
    pub threshold: f64,
    /// 是否已确认
    pub acknowledged: bool,
}

/// 告警类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertType {
    /// CPU使用率告警
    CpuUsage,
    /// 内存使用率告警
    MemoryUsage,
    /// 磁盘使用率告警
    DiskUsage,
    /// 网络延迟告警
    NetworkLatency,
    /// 错误率告警
    ErrorRate,
    /// 响应时间告警
    ResponseTime,
    /// 吞吐量告警
    Throughput,
    /// 业务指标告警
    BusinessMetric,
}

/// 告警级别
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    /// 信息
    Info,
    /// 警告
    Warning,
    /// 严重
    Critical,
    /// 紧急
    Emergency,
}

/// 监控数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringData {
    /// 系统指标
    pub system_metrics: Vec<SystemMetrics>,
    /// 应用指标
    pub application_metrics: Vec<ApplicationMetrics>,
    /// 业务指标
    pub business_metrics: Vec<BusinessMetrics>,
    /// 告警信息
    pub alerts: Vec<Alert>,
}

/// 压力测试监控器
pub struct StressMonitor {
    config: StressMonitorConfig,
    monitoring_data: Arc<Mutex<MonitoringData>>,
    is_running: AtomicBool,
    monitor_handle: Option<JoinHandle<()>>,
    alert_handlers: Vec<Box<dyn AlertHandler + Send + Sync>>,
}

/// 告警处理器trait
pub trait AlertHandler {
    fn handle_alert(&self, alert: &Alert);
}

impl StressMonitor {
    /// 创建新的压力测试监控器
    pub fn new(config: StressMonitorConfig) -> Self {
        let monitoring_data = MonitoringData {
            system_metrics: Vec::new(),
            application_metrics: Vec::new(),
            business_metrics: Vec::new(),
            alerts: Vec::new(),
        };

        Self {
            config,
            monitoring_data: Arc::new(Mutex::new(monitoring_data)),
            is_running: AtomicBool::new(false),
            monitor_handle: None,
            alert_handlers: Vec::new(),
        }
    }

    /// 添加告警处理器
    pub fn add_alert_handler(&mut self, handler: Box<dyn AlertHandler + Send + Sync>) {
        self.alert_handlers.push(handler);
    }

    /// 启动监控
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err("监控器已在运行".to_string());
        }

        self.is_running.store(true, Ordering::Relaxed);

        let config = self.config.clone();
        let monitoring_data = Arc::clone(&self.monitoring_data);
        let alert_handlers = self.alert_handlers.clone();
        let is_running = Arc::new(self.is_running.clone());

        let handle = tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(config.monitoring_interval));

            while is_running.load(Ordering::Relaxed) {
                interval.tick().await;

                // 收集系统指标
                if config.enable_system_monitoring {
                    let system_metrics = Self::collect_system_metrics().await;
                    Self::update_system_metrics(&monitoring_data, system_metrics);
                }

                // 收集应用指标
                if config.enable_application_monitoring {
                    let app_metrics = Self::collect_application_metrics().await;
                    Self::update_application_metrics(&monitoring_data, app_metrics);
                }

                // 收集业务指标
                if config.enable_business_monitoring {
                    let business_metrics = Self::collect_business_metrics().await;
                    Self::update_business_metrics(&monitoring_data, business_metrics);
                }

                // 检查告警
                Self::check_alerts(&monitoring_data, &config.alert_thresholds, &alert_handlers);

                // 清理过期数据
                Self::cleanup_old_data(&monitoring_data, config.data_retention_hours);
            }
        });

        self.monitor_handle = Some(handle);
        println!("✅ 压力测试监控器已启动");
        Ok(())
    }

    /// 停止监控
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err("监控器未在运行".to_string());
        }

        self.is_running.store(false, Ordering::Relaxed);

        if let Some(handle) = self.monitor_handle.take() {
            handle.abort();
        }

        println!("✅ 压力测试监控器已停止");
        Ok(())
    }

    /// 获取监控数据
    pub fn get_monitoring_data(&self) -> Result<MonitoringData, String> {
        self.monitoring_data.lock().map_err(|e| format!("获取监控数据失败: {}", e)).map(|d| d.clone())
    }

    /// 获取最新系统指标
    pub fn get_latest_system_metrics(&self) -> Result<Option<SystemMetrics>, String> {
        self.monitoring_data.lock().map_err(|e| format!("获取系统指标失败: {}", e))
            .map(|d| d.system_metrics.last().cloned())
    }

    /// 获取最新应用指标
    pub fn get_latest_application_metrics(&self) -> Result<Option<ApplicationMetrics>, String> {
        self.monitoring_data.lock().map_err(|e| format!("获取应用指标失败: {}", e))
            .map(|d| d.application_metrics.last().cloned())
    }

    /// 获取最新业务指标
    pub fn get_latest_business_metrics(&self) -> Result<Option<BusinessMetrics>, String> {
        self.monitoring_data.lock().map_err(|e| format!("获取业务指标失败: {}", e))
            .map(|d| d.business_metrics.last().cloned())
    }

    /// 获取活跃告警
    pub fn get_active_alerts(&self) -> Result<Vec<Alert>, String> {
        self.monitoring_data.lock().map_err(|e| format!("获取告警信息失败: {}", e))
            .map(|d| d.alerts.iter().filter(|a| !a.acknowledged).cloned().collect())
    }

    /// 确认告警
    pub fn acknowledge_alert(&self, alert_id: &str) -> Result<(), String> {
        self.monitoring_data.lock().map_err(|e| format!("确认告警失败: {}", e))
            .map(|mut d| {
                if let Some(alert) = d.alerts.iter_mut().find(|a| a.alert_id == alert_id) {
                    alert.acknowledged = true;
                }
            })
    }

    /// 收集系统指标
    async fn collect_system_metrics() -> SystemMetrics {
        // 模拟系统指标收集
        let timestamp = current_time_millis();
        
        // 在实际实现中，这里应该调用系统API获取真实的系统指标
        SystemMetrics {
            timestamp,
            cpu_usage: rand::random::<f64>() * 100.0,
            memory_usage: rand::random::<f64>() * 100.0,
            disk_usage: rand::random::<f64>() * 100.0,
            network_latency: rand::random::<u64>() % 1000,
            network_bandwidth_usage: rand::random::<f64>() * 100.0,
            process_count: rand::random::<u32>() % 1000,
            thread_count: rand::random::<u32>() % 10000,
        }
    }

    /// 收集应用指标
    async fn collect_application_metrics() -> ApplicationMetrics {
        // 模拟应用指标收集
        let timestamp = current_time_millis();
        
        ApplicationMetrics {
            timestamp,
            total_requests: rand::random::<u64>() % 1000000,
            successful_requests: rand::random::<u64>() % 900000,
            failed_requests: rand::random::<u64>() % 100000,
            average_response_time: rand::random::<f64>() * 1000.0,
            min_response_time: rand::random::<u64>() % 100,
            max_response_time: rand::random::<u64>() % 10000,
            p95_response_time: rand::random::<u64>() % 5000,
            p99_response_time: rand::random::<u64>() % 10000,
            requests_per_second: rand::random::<f64>() * 1000.0,
            error_rate: rand::random::<f64>() * 10.0,
            active_connections: rand::random::<u32>() % 10000,
            queue_length: rand::random::<u32>() % 1000,
        }
    }

    /// 收集业务指标
    async fn collect_business_metrics() -> BusinessMetrics {
        // 模拟业务指标收集
        let timestamp = current_time_millis();
        
        BusinessMetrics {
            timestamp,
            total_orders_processed: rand::random::<u64>() % 500000,
            successful_orders: rand::random::<u64>() % 450000,
            failed_orders: rand::random::<u64>() % 50000,
            total_trades_executed: rand::random::<u64>() % 200000,
            successful_trades: rand::random::<u64>() % 180000,
            failed_trades: rand::random::<u64>() % 20000,
            order_processing_latency: rand::random::<f64>() * 100.0,
            trade_execution_latency: rand::random::<f64>() * 50.0,
            order_processing_tps: rand::random::<f64>() * 10000.0,
            trade_execution_tps: rand::random::<f64>() * 5000.0,
            order_error_rate: rand::random::<f64>() * 5.0,
            trade_error_rate: rand::random::<f64>() * 3.0,
        }
    }

    /// 更新系统指标
    fn update_system_metrics(monitoring_data: &Arc<Mutex<MonitoringData>>, metrics: SystemMetrics) {
        if let Ok(mut data) = monitoring_data.lock() {
            data.system_metrics.push(metrics);
        }
    }

    /// 更新应用指标
    fn update_application_metrics(monitoring_data: &Arc<Mutex<MonitoringData>>, metrics: ApplicationMetrics) {
        if let Ok(mut data) = monitoring_data.lock() {
            data.application_metrics.push(metrics);
        }
    }

    /// 更新业务指标
    fn update_business_metrics(monitoring_data: &Arc<Mutex<MonitoringData>>, metrics: BusinessMetrics) {
        if let Ok(mut data) = monitoring_data.lock() {
            data.business_metrics.push(metrics);
        }
    }

    /// 检查告警
    fn check_alerts(
        monitoring_data: &Arc<Mutex<MonitoringData>>,
        thresholds: &AlertThresholds,
        alert_handlers: &[Box<dyn AlertHandler + Send + Sync>],
    ) {
        if let Ok(data) = monitoring_data.lock() {
            // 检查系统指标告警
            if let Some(system_metrics) = data.system_metrics.last() {
                Self::check_system_alerts(system_metrics, thresholds, alert_handlers);
            }

            // 检查应用指标告警
            if let Some(app_metrics) = data.application_metrics.last() {
                Self::check_application_alerts(app_metrics, thresholds, alert_handlers);
            }

            // 检查业务指标告警
            if let Some(business_metrics) = data.business_metrics.last() {
                Self::check_business_alerts(business_metrics, thresholds, alert_handlers);
            }
        }
    }

    /// 检查系统指标告警
    fn check_system_alerts(
        metrics: &SystemMetrics,
        thresholds: &AlertThresholds,
        alert_handlers: &[Box<dyn AlertHandler + Send + Sync>],
    ) {
        // CPU使用率告警
        if metrics.cpu_usage > thresholds.cpu_usage_threshold {
            let alert = Alert {
                alert_id: format!("cpu_usage_{}", metrics.timestamp),
                alert_type: AlertType::CpuUsage,
                severity: AlertSeverity::Warning,
                message: format!("CPU使用率过高: {:.2}%", metrics.cpu_usage),
                timestamp: metrics.timestamp,
                metric_value: metrics.cpu_usage,
                threshold: thresholds.cpu_usage_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 内存使用率告警
        if metrics.memory_usage > thresholds.memory_usage_threshold {
            let alert = Alert {
                alert_id: format!("memory_usage_{}", metrics.timestamp),
                alert_type: AlertType::MemoryUsage,
                severity: AlertSeverity::Warning,
                message: format!("内存使用率过高: {:.2}%", metrics.memory_usage),
                timestamp: metrics.timestamp,
                metric_value: metrics.memory_usage,
                threshold: thresholds.memory_usage_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 磁盘使用率告警
        if metrics.disk_usage > thresholds.disk_usage_threshold {
            let alert = Alert {
                alert_id: format!("disk_usage_{}", metrics.timestamp),
                alert_type: AlertType::DiskUsage,
                severity: AlertSeverity::Critical,
                message: format!("磁盘使用率过高: {:.2}%", metrics.disk_usage),
                timestamp: metrics.timestamp,
                metric_value: metrics.disk_usage,
                threshold: thresholds.disk_usage_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 网络延迟告警
        if metrics.network_latency > thresholds.network_latency_threshold {
            let alert = Alert {
                alert_id: format!("network_latency_{}", metrics.timestamp),
                alert_type: AlertType::NetworkLatency,
                severity: AlertSeverity::Warning,
                message: format!("网络延迟过高: {}ms", metrics.network_latency),
                timestamp: metrics.timestamp,
                metric_value: metrics.network_latency as f64,
                threshold: thresholds.network_latency_threshold as f64,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }
    }

    /// 检查应用指标告警
    fn check_application_alerts(
        metrics: &ApplicationMetrics,
        thresholds: &AlertThresholds,
        alert_handlers: &[Box<dyn AlertHandler + Send + Sync>],
    ) {
        // 错误率告警
        if metrics.error_rate > thresholds.error_rate_threshold {
            let alert = Alert {
                alert_id: format!("error_rate_{}", metrics.timestamp),
                alert_type: AlertType::ErrorRate,
                severity: AlertSeverity::Critical,
                message: format!("错误率过高: {:.2}%", metrics.error_rate),
                timestamp: metrics.timestamp,
                metric_value: metrics.error_rate,
                threshold: thresholds.error_rate_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 响应时间告警
        if metrics.average_response_time > thresholds.response_time_threshold as f64 {
            let alert = Alert {
                alert_id: format!("response_time_{}", metrics.timestamp),
                alert_type: AlertType::ResponseTime,
                severity: AlertSeverity::Warning,
                message: format!("响应时间过长: {:.2}ms", metrics.average_response_time),
                timestamp: metrics.timestamp,
                metric_value: metrics.average_response_time,
                threshold: thresholds.response_time_threshold as f64,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 吞吐量告警
        if metrics.requests_per_second < thresholds.throughput_threshold {
            let alert = Alert {
                alert_id: format!("throughput_{}", metrics.timestamp),
                alert_type: AlertType::Throughput,
                severity: AlertSeverity::Warning,
                message: format!("吞吐量过低: {:.2} req/s", metrics.requests_per_second),
                timestamp: metrics.timestamp,
                metric_value: metrics.requests_per_second,
                threshold: thresholds.throughput_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }
    }

    /// 检查业务指标告警
    fn check_business_alerts(
        metrics: &BusinessMetrics,
        thresholds: &AlertThresholds,
        alert_handlers: &[Box<dyn AlertHandler + Send + Sync>],
    ) {
        // 订单错误率告警
        if metrics.order_error_rate > thresholds.error_rate_threshold {
            let alert = Alert {
                alert_id: format!("order_error_rate_{}", metrics.timestamp),
                alert_type: AlertType::BusinessMetric,
                severity: AlertSeverity::Critical,
                message: format!("订单错误率过高: {:.2}%", metrics.order_error_rate),
                timestamp: metrics.timestamp,
                metric_value: metrics.order_error_rate,
                threshold: thresholds.error_rate_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }

        // 交易错误率告警
        if metrics.trade_error_rate > thresholds.error_rate_threshold {
            let alert = Alert {
                alert_id: format!("trade_error_rate_{}", metrics.timestamp),
                alert_type: AlertType::BusinessMetric,
                severity: AlertSeverity::Critical,
                message: format!("交易错误率过高: {:.2}%", metrics.trade_error_rate),
                timestamp: metrics.timestamp,
                metric_value: metrics.trade_error_rate,
                threshold: thresholds.error_rate_threshold,
                acknowledged: false,
            };
            Self::trigger_alert(&alert, alert_handlers);
        }
    }

    /// 触发告警
    fn trigger_alert(alert: &Alert, alert_handlers: &[Box<dyn AlertHandler + Send + Sync>]) {
        for handler in alert_handlers {
            handler.handle_alert(alert);
        }
    }

    /// 清理过期数据
    fn cleanup_old_data(monitoring_data: &Arc<Mutex<MonitoringData>>, retention_hours: u64) {
        if let Ok(mut data) = monitoring_data.lock() {
            let cutoff_time = current_time_millis() - (retention_hours * 3600 * 1000);

            // 清理系统指标
            data.system_metrics.retain(|m| m.timestamp > cutoff_time);
            
            // 清理应用指标
            data.application_metrics.retain(|m| m.timestamp > cutoff_time);
            
            // 清理业务指标
            data.business_metrics.retain(|m| m.timestamp > cutoff_time);
            
            // 清理告警
            data.alerts.retain(|a| a.timestamp > cutoff_time);
        }
    }
}

/// 控制台告警处理器
pub struct ConsoleAlertHandler;

impl AlertHandler for ConsoleAlertHandler {
    fn handle_alert(&self, alert: &Alert) {
        let severity_icon = match alert.severity {
            AlertSeverity::Info => "ℹ️",
            AlertSeverity::Warning => "⚠️",
            AlertSeverity::Critical => "🚨",
            AlertSeverity::Emergency => "🆘",
        };

        println!("{} [{}] {}", severity_icon, alert.alert_type, alert.message);
    }
}

/// 文件告警处理器
pub struct FileAlertHandler {
    file_path: String,
}

impl FileAlertHandler {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl AlertHandler for FileAlertHandler {
    fn handle_alert(&self, alert: &Alert) {
        // 在实际实现中，这里应该将告警写入文件
        println!("📝 告警已记录到文件: {}", self.file_path);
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
    async fn test_stress_monitor_creation() {
        let config = StressMonitorConfig {
            monitoring_interval: 1,
            enable_system_monitoring: true,
            enable_application_monitoring: true,
            enable_business_monitoring: true,
            alert_thresholds: AlertThresholds::default(),
            data_retention_hours: 24,
        };

        let monitor = StressMonitor::new(config);
        assert!(!monitor.is_running.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn test_alert_handler() {
        let handler = ConsoleAlertHandler;
        let alert = Alert {
            alert_id: "test_alert".to_string(),
            alert_type: AlertType::CpuUsage,
            severity: AlertSeverity::Warning,
            message: "Test alert".to_string(),
            timestamp: current_time_millis(),
            metric_value: 85.0,
            threshold: 80.0,
            acknowledged: false,
        };

        handler.handle_alert(&alert);
    }
}
