//! 指标收集
//!
//! 实现高性能的指标收集和聚合系统

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{debug, info};

/// 指标配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    /// 是否启用指标收集
    pub enable_metrics: bool,
    /// 指标收集间隔（秒）
    pub collection_interval_seconds: u64,
    /// 指标保留时间（秒）
    pub retention_seconds: u64,
    /// 是否启用实时指标
    pub enable_realtime_metrics: bool,
    /// 是否启用历史指标
    pub enable_historical_metrics: bool,
    /// 历史指标聚合间隔（秒）
    pub aggregation_interval_seconds: u64,
    /// 是否启用指标缓存
    pub enable_metrics_cache: bool,
    /// 指标缓存大小
    pub metrics_cache_size: usize,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enable_metrics: true,
            collection_interval_seconds: 1,
            retention_seconds: 3600,
            enable_realtime_metrics: true,
            enable_historical_metrics: true,
            aggregation_interval_seconds: 60,
            enable_metrics_cache: true,
            metrics_cache_size: 10000,
        }
    }
}

/// 指标类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Summary,
    Rate,
}

/// 指标值
#[derive(Debug, Clone)]
pub enum MetricValue {
    Counter(f64),
    Gauge(f64),
    Histogram(Vec<f64>),
    Summary(Vec<f64>),
    Rate(f64),
}

/// 指标标签
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MetricLabel {
    pub name: String,
    pub value: String,
}

/// 指标数据点
#[derive(Debug, Clone)]
pub struct MetricDataPoint {
    pub timestamp: u64,
    pub value: MetricValue,
    pub labels: Vec<MetricLabel>,
}

/// 指标定义
#[derive(Debug, Clone)]
pub struct MetricDefinition {
    pub name: String,
    pub description: String,
    pub metric_type: MetricType,
    pub unit: Option<String>,
    pub labels: Vec<String>,
    pub data_points: Vec<MetricDataPoint>,
}

/// 指标统计信息
#[derive(Debug, Clone, Default)]
pub struct MetricsStats {
    pub total_metrics: u64,
    pub counter_metrics: u64,
    pub gauge_metrics: u64,
    pub histogram_metrics: u64,
    pub summary_metrics: u64,
    pub rate_metrics: u64,
    pub total_data_points: u64,
    pub avg_collection_time_ns: u64,
    pub min_collection_time_ns: u64,
    pub max_collection_time_ns: u64,
}

/// 指标收集器
pub struct MetricsCollector {
    config: MetricsConfig,
    stats: MetricsStats,
    metrics: Arc<Mutex<HashMap<String, MetricDefinition>>>,
    is_running: bool,
    collection_handle: Option<tokio::task::JoinHandle<()>>,
}

impl MetricsCollector {
    /// 创建新的指标收集器
    pub fn new(config: MetricsConfig) -> Self {
        Self {
            config,
            stats: MetricsStats::default(),
            metrics: Arc::new(Mutex::new(HashMap::new())),
            is_running: false,
            collection_handle: None,
        }
    }

    /// 启动指标收集器
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running {
            return Err("Metrics collector is already running".to_string());
        }

        if !self.config.enable_metrics {
            return Err("Metrics collection is disabled".to_string());
        }

        info!("启动指标收集器...");

        // 注册默认指标
        self.register_default_metrics()?;

        // 启动指标收集循环
        self.start_collection_loop().await?;

        self.is_running = true;
        info!("指标收集器已启动");
        Ok(())
    }

    /// 注册默认指标
    fn register_default_metrics(&mut self) -> Result<(), String> {
        // 注册订单处理指标
        self.register_counter(
            "order_processing_total",
            "Total number of orders processed",
            vec![
                "symbol".to_string(),
                "side".to_string(),
                "status".to_string(),
            ],
            Some("orders".to_string()),
        )?;

        // 注册交易执行指标
        self.register_counter(
            "trade_execution_total",
            "Total number of trades executed",
            vec!["symbol".to_string(), "side".to_string()],
            Some("trades".to_string()),
        )?;

        // 注册延迟指标
        self.register_histogram(
            "order_processing_duration_seconds",
            "Order processing duration in seconds",
            vec!["symbol".to_string(), "operation".to_string()],
            Some("seconds".to_string()),
        )?;

        // 注册内存使用指标
        self.register_gauge(
            "memory_usage_bytes",
            "Memory usage in bytes",
            vec!["type".to_string()],
            Some("bytes".to_string()),
        )?;

        // 注册CPU使用指标
        self.register_gauge(
            "cpu_usage_percent",
            "CPU usage percentage",
            vec!["core".to_string()],
            Some("percent".to_string()),
        )?;

        // 注册活跃连接数指标
        self.register_gauge(
            "active_connections",
            "Number of active connections",
            vec!["type".to_string()],
            None,
        )?;

        // 注册队列长度指标
        self.register_gauge(
            "queue_length",
            "Current queue length",
            vec!["queue_name".to_string()],
            None,
        )?;

        // 注册错误率指标
        self.register_gauge(
            "error_rate",
            "Error rate percentage",
            vec!["component".to_string()],
            Some("percent".to_string()),
        )?;

        // 注册吞吐量指标
        self.register_rate(
            "orders_per_second",
            "Orders processed per second",
            vec!["symbol".to_string()],
            Some("orders/second".to_string()),
        )?;

        info!("注册了默认指标");
        Ok(())
    }

    /// 注册计数器指标
    pub fn register_counter(
        &mut self,
        name: &str,
        description: &str,
        labels: Vec<String>,
        unit: Option<String>,
    ) -> Result<(), String> {
        let metric = MetricDefinition {
            name: name.to_string(),
            description: description.to_string(),
            metric_type: MetricType::Counter,
            unit,
            labels,
            data_points: Vec::new(),
        };

        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(name.to_string(), metric);
        self.stats.total_metrics += 1;
        self.stats.counter_metrics += 1;

        Ok(())
    }

    /// 注册仪表盘指标
    pub fn register_gauge(
        &mut self,
        name: &str,
        description: &str,
        labels: Vec<String>,
        unit: Option<String>,
    ) -> Result<(), String> {
        let metric = MetricDefinition {
            name: name.to_string(),
            description: description.to_string(),
            metric_type: MetricType::Gauge,
            unit,
            labels,
            data_points: Vec::new(),
        };

        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(name.to_string(), metric);
        self.stats.total_metrics += 1;
        self.stats.gauge_metrics += 1;

        Ok(())
    }

    /// 注册直方图指标
    pub fn register_histogram(
        &mut self,
        name: &str,
        description: &str,
        labels: Vec<String>,
        unit: Option<String>,
    ) -> Result<(), String> {
        let metric = MetricDefinition {
            name: name.to_string(),
            description: description.to_string(),
            metric_type: MetricType::Histogram,
            unit,
            labels,
            data_points: Vec::new(),
        };

        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(name.to_string(), metric);
        self.stats.total_metrics += 1;
        self.stats.histogram_metrics += 1;

        Ok(())
    }

    /// 注册摘要指标
    pub fn register_summary(
        &mut self,
        name: &str,
        description: &str,
        labels: Vec<String>,
        unit: Option<String>,
    ) -> Result<(), String> {
        let metric = MetricDefinition {
            name: name.to_string(),
            description: description.to_string(),
            metric_type: MetricType::Summary,
            unit,
            labels,
            data_points: Vec::new(),
        };

        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(name.to_string(), metric);
        self.stats.total_metrics += 1;
        self.stats.summary_metrics += 1;

        Ok(())
    }

    /// 注册速率指标
    pub fn register_rate(
        &mut self,
        name: &str,
        description: &str,
        labels: Vec<String>,
        unit: Option<String>,
    ) -> Result<(), String> {
        let metric = MetricDefinition {
            name: name.to_string(),
            description: description.to_string(),
            metric_type: MetricType::Rate,
            unit,
            labels,
            data_points: Vec::new(),
        };

        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(name.to_string(), metric);
        self.stats.total_metrics += 1;
        self.stats.rate_metrics += 1;

        Ok(())
    }

    /// 记录指标值
    pub fn record_metric(
        &mut self,
        name: &str,
        value: f64,
        labels: Vec<MetricLabel>,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Gauge(value),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Metric {} not found", name));
        }

        Ok(())
    }

    /// 增加计数器指标
    pub fn increment_counter(
        &mut self,
        name: &str,
        labels: Vec<MetricLabel>,
        value: f64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Counter(value),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Counter metric {} not found", name));
        }

        Ok(())
    }

    /// 设置仪表盘指标
    pub fn set_gauge(
        &mut self,
        name: &str,
        labels: Vec<MetricLabel>,
        value: f64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Gauge(value),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Gauge metric {} not found", name));
        }

        Ok(())
    }

    /// 观察直方图指标
    pub fn observe_histogram(
        &mut self,
        name: &str,
        labels: Vec<MetricLabel>,
        value: f64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Histogram(vec![value]),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Histogram metric {} not found", name));
        }

        Ok(())
    }

    /// 观察摘要指标
    pub fn observe_summary(
        &mut self,
        name: &str,
        labels: Vec<MetricLabel>,
        value: f64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Summary(vec![value]),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Summary metric {} not found", name));
        }

        Ok(())
    }

    /// 记录速率指标
    pub fn record_rate(
        &mut self,
        name: &str,
        labels: Vec<MetricLabel>,
        value: f64,
    ) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let data_point = MetricDataPoint {
            timestamp,
            value: MetricValue::Rate(value),
            labels,
        };

        let mut metrics = self.metrics.lock().unwrap();
        if let Some(metric) = metrics.get_mut(name) {
            metric.data_points.push(data_point);
            self.stats.total_data_points += 1;

            // 限制数据点数量
            if metric.data_points.len() > 1000 {
                metric.data_points.remove(0);
            }
        } else {
            return Err(format!("Rate metric {} not found", name));
        }

        Ok(())
    }

    /// 启动指标收集循环
    async fn start_collection_loop(&mut self) -> Result<(), String> {
        let metrics = self.metrics.clone();
        let config = self.config.clone();
        let stats = Arc::new(Mutex::new(self.stats.clone()));

        let handle = tokio::spawn(async move {
            let mut interval =
                tokio::time::interval(Duration::from_secs(config.collection_interval_seconds));

            loop {
                interval.tick().await;

                let start_time = Instant::now();

                // 收集系统指标
                Self::collect_system_metrics(&metrics, &stats).await;

                // 收集应用指标
                Self::collect_application_metrics(&metrics, &stats).await;

                // 清理过期数据
                Self::cleanup_expired_data(&metrics, &config).await;

                let collection_time = start_time.elapsed().as_nanos() as u64;

                // 更新统计信息
                if let Ok(mut stats_guard) = stats.lock() {
                    if stats_guard.min_collection_time_ns == 0
                        || collection_time < stats_guard.min_collection_time_ns
                    {
                        stats_guard.min_collection_time_ns = collection_time;
                    }
                    if collection_time > stats_guard.max_collection_time_ns {
                        stats_guard.max_collection_time_ns = collection_time;
                    }
                    stats_guard.avg_collection_time_ns = (stats_guard.avg_collection_time_ns
                        * (stats_guard.total_metrics - 1)
                        + collection_time)
                        / stats_guard.total_metrics;
                }
            }
        });

        self.collection_handle = Some(handle);
        Ok(())
    }

    /// 收集系统指标
    async fn collect_system_metrics(
        metrics: &Arc<Mutex<HashMap<String, MetricDefinition>>>,
        stats: &Arc<Mutex<MetricsStats>>,
    ) {
        // 收集内存使用指标
        if let Ok(mut metrics_guard) = metrics.lock() {
            if let Some(metric) = metrics_guard.get_mut("memory_usage_bytes") {
                // 这里应该实现实际的内存使用收集
                // 为了演示，我们使用模拟值
                let data_point = MetricDataPoint {
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    value: MetricValue::Gauge(1024.0 * 1024.0 * 100.0), // 100MB
                    labels: vec![MetricLabel {
                        name: "type".to_string(),
                        value: "heap".to_string(),
                    }],
                };
                metric.data_points.push(data_point);
            }
        }

        // 收集CPU使用指标
        if let Ok(mut metrics_guard) = metrics.lock() {
            if let Some(metric) = metrics_guard.get_mut("cpu_usage_percent") {
                // 这里应该实现实际的CPU使用收集
                // 为了演示，我们使用模拟值
                let data_point = MetricDataPoint {
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    value: MetricValue::Gauge(25.0), // 25%
                    labels: vec![MetricLabel {
                        name: "core".to_string(),
                        value: "0".to_string(),
                    }],
                };
                metric.data_points.push(data_point);
            }
        }
    }

    /// 收集应用指标
    async fn collect_application_metrics(
        metrics: &Arc<Mutex<HashMap<String, MetricDefinition>>>,
        stats: &Arc<Mutex<MetricsStats>>,
    ) {
        // 这里应该实现实际的应用指标收集
        // 比如订单处理数量、交易执行数量等
        debug!("收集应用指标...");
    }

    /// 清理过期数据
    async fn cleanup_expired_data(
        metrics: &Arc<Mutex<HashMap<String, MetricDefinition>>>,
        config: &MetricsConfig,
    ) {
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let retention_threshold = current_time - config.retention_seconds;

        if let Ok(mut metrics_guard) = metrics.lock() {
            for metric in metrics_guard.values_mut() {
                metric
                    .data_points
                    .retain(|data_point| data_point.timestamp > retention_threshold);
            }
        }
    }

    /// 获取指标数据
    pub fn get_metric_data(&self, name: &str) -> Option<Vec<MetricDataPoint>> {
        let metrics = self.metrics.lock().unwrap();
        metrics.get(name).map(|metric| metric.data_points.clone())
    }

    /// 获取所有指标
    pub fn get_all_metrics(&self) -> Vec<MetricDefinition> {
        let metrics = self.metrics.lock().unwrap();
        metrics.values().cloned().collect()
    }

    /// 获取统计信息
    pub fn get_stats(&self) -> MetricsStats {
        self.stats.clone()
    }

    /// 检查是否正在运行
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// 停止指标收集器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running {
            return Err("Metrics collector is not running".to_string());
        }

        // 停止收集循环
        if let Some(handle) = self.collection_handle.take() {
            handle.abort();
        }

        self.is_running = false;
        info!("指标收集器已停止");
        Ok(())
    }
}

/// 指标收集器构建器
pub struct MetricsCollectorBuilder {
    config: MetricsConfig,
}

impl MetricsCollectorBuilder {
    pub fn new() -> Self {
        Self {
            config: MetricsConfig::default(),
        }
    }

    pub fn enable_metrics(mut self, enabled: bool) -> Self {
        self.config.enable_metrics = enabled;
        self
    }

    pub fn collection_interval(mut self, interval: u64) -> Self {
        self.config.collection_interval_seconds = interval;
        self
    }

    pub fn retention_seconds(mut self, retention: u64) -> Self {
        self.config.retention_seconds = retention;
        self
    }

    pub fn enable_realtime_metrics(mut self, enabled: bool) -> Self {
        self.config.enable_realtime_metrics = enabled;
        self
    }

    pub fn enable_historical_metrics(mut self, enabled: bool) -> Self {
        self.config.enable_historical_metrics = enabled;
        self
    }

    pub fn aggregation_interval(mut self, interval: u64) -> Self {
        self.config.aggregation_interval_seconds = interval;
        self
    }

    pub fn enable_metrics_cache(mut self, enabled: bool) -> Self {
        self.config.enable_metrics_cache = enabled;
        self
    }

    pub fn metrics_cache_size(mut self, size: usize) -> Self {
        self.config.metrics_cache_size = size;
        self
    }

    pub fn build(self) -> MetricsCollector {
        MetricsCollector::new(self.config)
    }
}

impl Default for MetricsCollectorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_collector_creation() {
        let collector = MetricsCollectorBuilder::new()
            .enable_metrics(true)
            .collection_interval(1)
            .retention_seconds(3600)
            .build();

        assert!(!collector.is_running());
        assert_eq!(collector.get_stats().total_metrics, 0);
    }

    #[tokio::test]
    async fn test_metric_registration() {
        let mut collector = MetricsCollectorBuilder::new().build();

        // 注册计数器
        let result = collector.register_counter(
            "test_counter",
            "Test counter metric",
            vec!["label1".to_string()],
            None,
        );
        assert!(result.is_ok());

        // 注册仪表盘
        let result = collector.register_gauge(
            "test_gauge",
            "Test gauge metric",
            vec!["label1".to_string()],
            None,
        );
        assert!(result.is_ok());

        let stats = collector.get_stats();
        assert_eq!(stats.total_metrics, 2);
        assert_eq!(stats.counter_metrics, 1);
        assert_eq!(stats.gauge_metrics, 1);
    }

    #[tokio::test]
    async fn test_metric_operations() {
        let mut collector = MetricsCollectorBuilder::new().build();

        // 启动收集器
        collector.start().await.unwrap();

        // 注册计数器
        collector
            .register_counter(
                "test_counter",
                "Test counter metric",
                vec!["label1".to_string()],
                None,
            )
            .unwrap();

        // 增加计数器
        let labels = vec![MetricLabel {
            name: "label1".to_string(),
            value: "value1".to_string(),
        }];
        let result = collector.increment_counter("test_counter", labels, 1.0);
        assert!(result.is_ok());

        // 注册仪表盘
        collector
            .register_gauge(
                "test_gauge",
                "Test gauge metric",
                vec!["label1".to_string()],
                None,
            )
            .unwrap();

        // 设置仪表盘
        let labels = vec![MetricLabel {
            name: "label1".to_string(),
            value: "value1".to_string(),
        }];
        let result = collector.set_gauge("test_gauge", labels, 42.0);
        assert!(result.is_ok());

        // 停止收集器
        collector.stop().await.unwrap();
    }

    #[tokio::test]
    async fn test_metric_data_retrieval() {
        let mut collector = MetricsCollectorBuilder::new().build();

        // 启动收集器
        collector.start().await.unwrap();

        // 注册仪表盘
        collector
            .register_gauge(
                "test_gauge",
                "Test gauge metric",
                vec!["label1".to_string()],
                None,
            )
            .unwrap();

        // 设置一些值
        let labels = vec![MetricLabel {
            name: "label1".to_string(),
            value: "value1".to_string(),
        }];
        collector.set_gauge("test_gauge", labels, 42.0).unwrap();

        // 获取指标数据
        let data = collector.get_metric_data("test_gauge");
        assert!(data.is_some());
        assert_eq!(data.unwrap().len(), 1);

        // 停止收集器
        collector.stop().await.unwrap();
    }
}
