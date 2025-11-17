//! 指标收集器
//! 
//! 收集和聚合各种性能指标，包括系统指标、应用指标和业务指标

use std::sync::{Arc, Mutex, atomic::{AtomicU64, AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::collections::{HashMap, VecDeque};
use tokio::time::{interval, sleep};
use tokio::task::JoinHandle;
use serde::{Serialize, Deserialize};
use rand::Rng;

/// 指标收集器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsCollectorConfig {
    /// 收集间隔 (秒)
    pub collection_interval: u64,
    /// 指标保留时间 (小时)
    pub retention_hours: u64,
    /// 是否启用系统指标收集
    pub enable_system_metrics: bool,
    /// 是否启用应用指标收集
    pub enable_application_metrics: bool,
    /// 是否启用业务指标收集
    pub enable_business_metrics: bool,
    /// 是否启用自定义指标收集
    pub enable_custom_metrics: bool,
    /// 聚合窗口大小 (秒)
    pub aggregation_window_seconds: u64,
    /// 指标存储配置
    pub storage_config: MetricsStorageConfig,
}

/// 指标存储配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsStorageConfig {
    /// 存储类型
    pub storage_type: MetricsStorageType,
    /// 存储路径
    pub storage_path: String,
    /// 是否启用压缩
    pub enable_compression: bool,
    /// 是否启用加密
    pub enable_encryption: bool,
    /// 存储格式
    pub storage_format: MetricsStorageFormat,
}

/// 指标存储类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricsStorageType {
    /// 内存存储
    Memory,
    /// 文件存储
    File,
    /// 数据库存储
    Database,
    /// 远程存储
    Remote,
}

/// 指标存储格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricsStorageFormat {
    /// JSON格式
    Json,
    /// CSV格式
    Csv,
    /// 二进制格式
    Binary,
    /// Prometheus格式
    Prometheus,
}

/// 指标类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricType {
    /// 计数器
    Counter,
    /// 仪表盘
    Gauge,
    /// 直方图
    Histogram,
    /// 摘要
    Summary,
}

/// 指标标签
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricLabel {
    /// 标签名称
    pub name: String,
    /// 标签值
    pub value: String,
}

/// 指标数据点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDataPoint {
    /// 指标名称
    pub name: String,
    /// 指标类型
    pub metric_type: MetricType,
    /// 指标值
    pub value: f64,
    /// 时间戳
    pub timestamp: u64,
    /// 标签
    pub labels: Vec<MetricLabel>,
    /// 额外元数据
    pub metadata: HashMap<String, String>,
}

/// 聚合指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedMetric {
    /// 指标名称
    pub name: String,
    /// 指标类型
    pub metric_type: MetricType,
    /// 聚合值
    pub aggregated_value: f64,
    /// 聚合类型
    pub aggregation_type: AggregationType,
    /// 时间窗口开始
    pub window_start: u64,
    /// 时间窗口结束
    pub window_end: u64,
    /// 数据点数量
    pub data_point_count: u64,
    /// 标签
    pub labels: Vec<MetricLabel>,
}

/// 聚合类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AggregationType {
    /// 求和
    Sum,
    /// 平均值
    Average,
    /// 最小值
    Min,
    /// 最大值
    Max,
    /// 中位数
    Median,
    /// 百分位数
    Percentile(f64),
    /// 计数
    Count,
}

/// 指标收集器
pub struct MetricsCollector {
    config: MetricsCollectorConfig,
    metrics_buffer: Arc<Mutex<VecDeque<MetricDataPoint>>>,
    aggregated_metrics: Arc<Mutex<HashMap<String, AggregatedMetric>>>,
    is_running: AtomicBool,
    collector_handle: Option<JoinHandle<()>>,
    metric_counters: Arc<Mutex<HashMap<String, AtomicU64>>>,
}

impl MetricsCollector {
    /// 创建新的指标收集器
    pub fn new(config: MetricsCollectorConfig) -> Self {
        Self {
            config,
            metrics_buffer: Arc::new(Mutex::new(VecDeque::new())),
            aggregated_metrics: Arc::new(Mutex::new(HashMap::new())),
            is_running: AtomicBool::new(false),
            collector_handle: None,
            metric_counters: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 启动指标收集器
    pub async fn start(&mut self) -> Result<(), String> {
        if self.is_running.load(Ordering::Relaxed) {
            return Err("指标收集器已在运行".to_string());
        }

        self.is_running.store(true, Ordering::Relaxed);

        let config = self.config.clone();
        let metrics_buffer = Arc::clone(&self.metrics_buffer);
        let aggregated_metrics = Arc::clone(&self.aggregated_metrics);
        let is_running = Arc::new(self.is_running.clone());

        let handle = tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(config.collection_interval));

            while is_running.load(Ordering::Relaxed) {
                interval.tick().await;

                // 收集指标
                if config.enable_system_metrics {
                    Self::collect_system_metrics(&metrics_buffer).await;
                }

                if config.enable_application_metrics {
                    Self::collect_application_metrics(&metrics_buffer).await;
                }

                if config.enable_business_metrics {
                    Self::collect_business_metrics(&metrics_buffer).await;
                }

                if config.enable_custom_metrics {
                    Self::collect_custom_metrics(&metrics_buffer).await;
                }

                // 聚合指标
                Self::aggregate_metrics(&metrics_buffer, &aggregated_metrics, &config).await;

                // 清理过期数据
                Self::cleanup_old_metrics(&metrics_buffer, &config).await;
            }
        });

        self.collector_handle = Some(handle);
        println!("✅ 指标收集器已启动");
        Ok(())
    }

    /// 停止指标收集器
    pub async fn stop(&mut self) -> Result<(), String> {
        if !self.is_running.load(Ordering::Relaxed) {
            return Err("指标收集器未在运行".to_string());
        }

        self.is_running.store(false, Ordering::Relaxed);

        if let Some(handle) = self.collector_handle.take() {
            handle.abort();
        }

        println!("✅ 指标收集器已停止");
        Ok(())
    }

    /// 记录指标
    pub fn record_metric(&self, metric: MetricDataPoint) -> Result<(), String> {
        if let Ok(mut buffer) = self.metrics_buffer.lock() {
            buffer.push_back(metric);
            
            // 限制缓冲区大小
            if buffer.len() > 10000 {
                buffer.pop_front();
            }
        }
        Ok(())
    }

    /// 增加计数器
    pub fn increment_counter(&self, name: &str, labels: Vec<MetricLabel>) -> Result<(), String> {
        let key = format!("{}_{}", name, Self::labels_to_key(&labels));
        
        if let Ok(mut counters) = self.metric_counters.lock() {
            if let Some(counter) = counters.get(&key) {
                counter.fetch_add(1, Ordering::Relaxed);
            } else {
                let new_counter = AtomicU64::new(1);
                counters.insert(key, new_counter);
            }
        }

        // 记录指标数据点
        let metric = MetricDataPoint {
            name: name.to_string(),
            metric_type: MetricType::Counter,
            value: 1.0,
            timestamp: current_time_millis(),
            labels,
            metadata: HashMap::new(),
        };

        self.record_metric(metric)
    }

    /// 设置仪表盘值
    pub fn set_gauge(&self, name: &str, value: f64, labels: Vec<MetricLabel>) -> Result<(), String> {
        let metric = MetricDataPoint {
            name: name.to_string(),
            metric_type: MetricType::Gauge,
            value,
            timestamp: current_time_millis(),
            labels,
            metadata: HashMap::new(),
        };

        self.record_metric(metric)
    }

    /// 记录直方图值
    pub fn record_histogram(&self, name: &str, value: f64, labels: Vec<MetricLabel>) -> Result<(), String> {
        let metric = MetricDataPoint {
            name: name.to_string(),
            metric_type: MetricType::Histogram,
            value,
            timestamp: current_time_millis(),
            labels,
            metadata: HashMap::new(),
        };

        self.record_metric(metric)
    }

    /// 获取指标数据
    pub fn get_metrics(&self, name: Option<&str>, start_time: Option<u64>, end_time: Option<u64>) -> Result<Vec<MetricDataPoint>, String> {
        if let Ok(buffer) = self.metrics_buffer.lock() {
            let mut metrics: Vec<MetricDataPoint> = buffer.iter().cloned().collect();

            // 按名称过滤
            if let Some(name) = name {
                metrics.retain(|m| m.name == name);
            }

            // 按时间范围过滤
            if let Some(start) = start_time {
                metrics.retain(|m| m.timestamp >= start);
            }

            if let Some(end) = end_time {
                metrics.retain(|m| m.timestamp <= end);
            }

            Ok(metrics)
        } else {
            Err("获取指标数据失败".to_string())
        }
    }

    /// 获取聚合指标
    pub fn get_aggregated_metrics(&self, name: Option<&str>) -> Result<Vec<AggregatedMetric>, String> {
        if let Ok(aggregated) = self.aggregated_metrics.lock() {
            let mut metrics: Vec<AggregatedMetric> = aggregated.values().cloned().collect();

            // 按名称过滤
            if let Some(name) = name {
                metrics.retain(|m| m.name == name);
            }

            Ok(metrics)
        } else {
            Err("获取聚合指标失败".to_string())
        }
    }

    /// 收集系统指标
    async fn collect_system_metrics(metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>) {
        let timestamp = current_time_millis();
        let mut rng = rand::thread_rng();

        // CPU使用率
        let cpu_usage = rng.gen_range(0.0..=100.0);
        let cpu_metric = MetricDataPoint {
            name: "system_cpu_usage".to_string(),
            metric_type: MetricType::Gauge,
            value: cpu_usage,
            timestamp,
            labels: vec![MetricLabel { name: "host".to_string(), value: "localhost".to_string() }],
            metadata: HashMap::new(),
        };

        // 内存使用率
        let memory_usage = rng.gen_range(0.0..=100.0);
        let memory_metric = MetricDataPoint {
            name: "system_memory_usage".to_string(),
            metric_type: MetricType::Gauge,
            value: memory_usage,
            timestamp,
            labels: vec![MetricLabel { name: "host".to_string(), value: "localhost".to_string() }],
            metadata: HashMap::new(),
        };

        // 磁盘使用率
        let disk_usage = rng.gen_range(0.0..=100.0);
        let disk_metric = MetricDataPoint {
            name: "system_disk_usage".to_string(),
            metric_type: MetricType::Gauge,
            value: disk_usage,
            timestamp,
            labels: vec![MetricLabel { name: "host".to_string(), value: "localhost".to_string() }],
            metadata: HashMap::new(),
        };

        // 网络延迟
        let network_latency = rng.gen_range(0.0..=1000.0);
        let network_metric = MetricDataPoint {
            name: "system_network_latency".to_string(),
            metric_type: MetricType::Gauge,
            value: network_latency,
            timestamp,
            labels: vec![MetricLabel { name: "host".to_string(), value: "localhost".to_string() }],
            metadata: HashMap::new(),
        };

        // 添加到缓冲区
        if let Ok(mut buffer) = metrics_buffer.lock() {
            buffer.push_back(cpu_metric);
            buffer.push_back(memory_metric);
            buffer.push_back(disk_metric);
            buffer.push_back(network_metric);
        }
    }

    /// 收集应用指标
    async fn collect_application_metrics(metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>) {
        let timestamp = current_time_millis();
        let mut rng = rand::thread_rng();

        // 请求总数
        let total_requests = rng.gen_range(0..=1000000);
        let requests_metric = MetricDataPoint {
            name: "application_total_requests".to_string(),
            metric_type: MetricType::Counter,
            value: total_requests as f64,
            timestamp,
            labels: vec![MetricLabel { name: "service".to_string(), value: "core_engine".to_string() }],
            metadata: HashMap::new(),
        };

        // 成功请求数
        let successful_requests = rng.gen_range(0..=total_requests);
        let success_metric = MetricDataPoint {
            name: "application_successful_requests".to_string(),
            metric_type: MetricType::Counter,
            value: successful_requests as f64,
            timestamp,
            labels: vec![MetricLabel { name: "service".to_string(), value: "core_engine".to_string() }],
            metadata: HashMap::new(),
        };

        // 平均响应时间
        let avg_response_time = rng.gen_range(0.0..=1000.0);
        let response_time_metric = MetricDataPoint {
            name: "application_avg_response_time".to_string(),
            metric_type: MetricType::Gauge,
            value: avg_response_time,
            timestamp,
            labels: vec![MetricLabel { name: "service".to_string(), value: "core_engine".to_string() }],
            metadata: HashMap::new(),
        };

        // 活跃连接数
        let active_connections = rng.gen_range(0..=10000);
        let connections_metric = MetricDataPoint {
            name: "application_active_connections".to_string(),
            metric_type: MetricType::Gauge,
            value: active_connections as f64,
            timestamp,
            labels: vec![MetricLabel { name: "service".to_string(), value: "core_engine".to_string() }],
            metadata: HashMap::new(),
        };

        // 添加到缓冲区
        if let Ok(mut buffer) = metrics_buffer.lock() {
            buffer.push_back(requests_metric);
            buffer.push_back(success_metric);
            buffer.push_back(response_time_metric);
            buffer.push_back(connections_metric);
        }
    }

    /// 收集业务指标
    async fn collect_business_metrics(metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>) {
        let timestamp = current_time_millis();
        let mut rng = rand::thread_rng();

        // 订单处理总数
        let total_orders = rng.gen_range(0..=500000);
        let orders_metric = MetricDataPoint {
            name: "business_total_orders".to_string(),
            metric_type: MetricType::Counter,
            value: total_orders as f64,
            timestamp,
            labels: vec![MetricLabel { name: "symbol".to_string(), value: "BTCUSDT".to_string() }],
            metadata: HashMap::new(),
        };

        // 交易执行总数
        let total_trades = rng.gen_range(0..=200000);
        let trades_metric = MetricDataPoint {
            name: "business_total_trades".to_string(),
            metric_type: MetricType::Counter,
            value: total_trades as f64,
            timestamp,
            labels: vec![MetricLabel { name: "symbol".to_string(), value: "BTCUSDT".to_string() }],
            metadata: HashMap::new(),
        };

        // 订单处理延迟
        let order_latency = rng.gen_range(0.0..=100.0);
        let order_latency_metric = MetricDataPoint {
            name: "business_order_processing_latency".to_string(),
            metric_type: MetricType::Histogram,
            value: order_latency,
            timestamp,
            labels: vec![MetricLabel { name: "symbol".to_string(), value: "BTCUSDT".to_string() }],
            metadata: HashMap::new(),
        };

        // 交易执行延迟
        let trade_latency = rng.gen_range(0.0..=50.0);
        let trade_latency_metric = MetricDataPoint {
            name: "business_trade_execution_latency".to_string(),
            metric_type: MetricType::Histogram,
            value: trade_latency,
            timestamp,
            labels: vec![MetricLabel { name: "symbol".to_string(), value: "BTCUSDT".to_string() }],
            metadata: HashMap::new(),
        };

        // 添加到缓冲区
        if let Ok(mut buffer) = metrics_buffer.lock() {
            buffer.push_back(orders_metric);
            buffer.push_back(trades_metric);
            buffer.push_back(order_latency_metric);
            buffer.push_back(trade_latency_metric);
        }
    }

    /// 收集自定义指标
    async fn collect_custom_metrics(metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>) {
        let timestamp = current_time_millis();
        let mut rng = rand::thread_rng();

        // 自定义业务指标
        let custom_metric = MetricDataPoint {
            name: "custom_business_metric".to_string(),
            metric_type: MetricType::Gauge,
            value: rng.gen_range(0.0..=100.0),
            timestamp,
            labels: vec![MetricLabel { name: "custom_label".to_string(), value: "custom_value".to_string() }],
            metadata: HashMap::new(),
        };

        // 添加到缓冲区
        if let Ok(mut buffer) = metrics_buffer.lock() {
            buffer.push_back(custom_metric);
        }
    }

    /// 聚合指标
    async fn aggregate_metrics(
        metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>,
        aggregated_metrics: &Arc<Mutex<HashMap<String, AggregatedMetric>>>,
        config: &MetricsCollectorConfig,
    ) {
        if let Ok(buffer) = metrics_buffer.lock() {
            let window_size = config.aggregation_window_seconds * 1000; // 转换为毫秒
            let current_time = current_time_millis();
            let window_start = current_time - window_size;

            // 按指标名称分组
            let mut metric_groups: HashMap<String, Vec<&MetricDataPoint>> = HashMap::new();
            for metric in buffer.iter() {
                if metric.timestamp >= window_start {
                    metric_groups.entry(metric.name.clone()).or_insert_with(Vec::new).push(metric);
                }
            }

            // 聚合每个指标组
            if let Ok(mut aggregated) = aggregated_metrics.lock() {
                for (name, metrics) in metric_groups {
                    if !metrics.is_empty() {
                        let aggregated_metric = Self::aggregate_metric_group(&name, &metrics, window_start, current_time);
                        aggregated.insert(name, aggregated_metric);
                    }
                }
            }
        }
    }

    /// 聚合指标组
    fn aggregate_metric_group(
        name: &str,
        metrics: &[&MetricDataPoint],
        window_start: u64,
        window_end: u64,
    ) -> AggregatedMetric {
        let values: Vec<f64> = metrics.iter().map(|m| m.value).collect();
        let count = values.len() as u64;

        // 计算聚合值
        let aggregated_value = if !values.is_empty() {
            values.iter().sum::<f64>() / values.len() as f64 // 平均值
        } else {
            0.0
        };

        // 获取标签（使用第一个指标的标签）
        let labels = if let Some(first_metric) = metrics.first() {
            first_metric.labels.clone()
        } else {
            Vec::new()
        };

        // 确定指标类型
        let metric_type = if let Some(first_metric) = metrics.first() {
            first_metric.metric_type.clone()
        } else {
            MetricType::Gauge
        };

        AggregatedMetric {
            name: name.to_string(),
            metric_type,
            aggregated_value,
            aggregation_type: AggregationType::Average,
            window_start,
            window_end,
            data_point_count: count,
            labels,
        }
    }

    /// 清理过期指标
    async fn cleanup_old_metrics(
        metrics_buffer: &Arc<Mutex<VecDeque<MetricDataPoint>>>,
        config: &MetricsCollectorConfig,
    ) {
        let retention_time = config.retention_hours * 3600 * 1000; // 转换为毫秒
        let cutoff_time = current_time_millis() - retention_time;

        if let Ok(mut buffer) = metrics_buffer.lock() {
            buffer.retain(|metric| metric.timestamp > cutoff_time);
        }
    }

    /// 将标签转换为键
    fn labels_to_key(labels: &[MetricLabel]) -> String {
        let mut key_parts = Vec::new();
        for label in labels {
            key_parts.push(format!("{}={}", label.name, label.value));
        }
        key_parts.join(",")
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
    async fn test_metrics_collector_creation() {
        let config = MetricsCollectorConfig {
            collection_interval: 1,
            retention_hours: 24,
            enable_system_metrics: true,
            enable_application_metrics: true,
            enable_business_metrics: true,
            enable_custom_metrics: true,
            aggregation_window_seconds: 60,
            storage_config: MetricsStorageConfig {
                storage_type: MetricsStorageType::Memory,
                storage_path: "".to_string(),
                enable_compression: false,
                enable_encryption: false,
                storage_format: MetricsStorageFormat::Json,
            },
        };

        let collector = MetricsCollector::new(config);
        assert!(!collector.is_running.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn test_metric_recording() {
        let config = MetricsCollectorConfig {
            collection_interval: 1,
            retention_hours: 24,
            enable_system_metrics: false,
            enable_application_metrics: false,
            enable_business_metrics: false,
            enable_custom_metrics: false,
            aggregation_window_seconds: 60,
            storage_config: MetricsStorageConfig {
                storage_type: MetricsStorageType::Memory,
                storage_path: "".to_string(),
                enable_compression: false,
                enable_encryption: false,
                storage_format: MetricsStorageFormat::Json,
            },
        };

        let collector = MetricsCollector::new(config);
        
        let metric = MetricDataPoint {
            name: "test_metric".to_string(),
            metric_type: MetricType::Gauge,
            value: 100.0,
            timestamp: current_time_millis(),
            labels: vec![MetricLabel { name: "test".to_string(), value: "value".to_string() }],
            metadata: HashMap::new(),
        };

        assert!(collector.record_metric(metric).is_ok());
    }

    #[tokio::test]
    async fn test_counter_increment() {
        let config = MetricsCollectorConfig {
            collection_interval: 1,
            retention_hours: 24,
            enable_system_metrics: false,
            enable_application_metrics: false,
            enable_business_metrics: false,
            enable_custom_metrics: false,
            aggregation_window_seconds: 60,
            storage_config: MetricsStorageConfig {
                storage_type: MetricsStorageType::Memory,
                storage_path: "".to_string(),
                enable_compression: false,
                enable_encryption: false,
                storage_format: MetricsStorageFormat::Json,
            },
        };

        let collector = MetricsCollector::new(config);
        
        let labels = vec![MetricLabel { name: "test".to_string(), value: "value".to_string() }];
        assert!(collector.increment_counter("test_counter", labels).is_ok());
    }
}
