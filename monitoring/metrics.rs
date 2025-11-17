//! 性能指标收集和监控

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{error, info};

/// 撮合引擎性能指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingEngineMetrics {
    /// 总订单数
    pub total_orders: u64,
    /// 每秒订单数
    pub orders_per_second: f64,
    /// 平均延迟（微秒）
    pub average_latency_us: f64,
    /// P99延迟（微秒）
    pub p99_latency_us: f64,
    /// 错误率
    pub error_rate: f64,
    /// 内存使用量（字节）
    pub memory_usage_bytes: u64,
    /// 活跃价格级别数
    pub active_price_levels: usize,
    /// 最佳买卖价差
    pub spread: u64,
    /// 最后交易价格
    pub last_trade_price: u64,
    /// 系统运行时间
    pub uptime_seconds: u64,
}

/// 原子指标收集器
pub struct AtomicMetricsCollector {
    // 订单统计
    total_orders: AtomicU64,
    orders_this_second: AtomicU64,
    last_second_timestamp: AtomicU64,

    // 延迟统计
    total_latency_ns: AtomicU64,
    latency_samples: AtomicUsize,
    max_latency_ns: AtomicU64,

    // 错误统计
    total_errors: AtomicU64,
    total_operations: AtomicU64,

    // 内存统计
    memory_usage: AtomicU64,

    // 价格级别统计
    active_price_levels: AtomicUsize,

    // 交易统计
    last_trade_price: AtomicU64,
    total_trades: AtomicU64,

    // 启动时间
    start_time: Instant,
}

impl AtomicMetricsCollector {
    pub fn new() -> Self {
        Self {
            total_orders: AtomicU64::new(0),
            orders_this_second: AtomicU64::new(0),
            last_second_timestamp: AtomicU64::new(0),
            total_latency_ns: AtomicU64::new(0),
            latency_samples: AtomicUsize::new(0),
            max_latency_ns: AtomicU64::new(0),
            total_errors: AtomicU64::new(0),
            total_operations: AtomicU64::new(0),
            memory_usage: AtomicU64::new(0),
            active_price_levels: AtomicUsize::new(0),
            last_trade_price: AtomicU64::new(0),
            total_trades: AtomicU64::new(0),
            start_time: Instant::now(),
        }
    }

    /// 记录订单处理
    pub fn record_order_processed(&self, latency_ns: u64) {
        self.total_orders.fetch_add(1, Ordering::Relaxed);
        self.total_operations.fetch_add(1, Ordering::Relaxed);

        // 更新延迟统计
        self.total_latency_ns
            .fetch_add(latency_ns, Ordering::Relaxed);
        self.latency_samples.fetch_add(1, Ordering::Relaxed);

        // 更新最大延迟
        let mut current_max = self.max_latency_ns.load(Ordering::Relaxed);
        while latency_ns > current_max {
            match self.max_latency_ns.compare_exchange_weak(
                current_max,
                latency_ns,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => current_max = actual,
            }
        }

        // 更新每秒订单数
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let last_second = self.last_second_timestamp.load(Ordering::Relaxed);
        if now > last_second {
            if self
                .last_second_timestamp
                .compare_exchange(last_second, now, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
            {
                let orders_this_second = self.orders_this_second.swap(0, Ordering::Relaxed);
                if orders_this_second > 0 {
                    info!("Orders per second: {}", orders_this_second);
                }
            }
        } else {
            self.orders_this_second.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// 记录错误
    pub fn record_error(&self) {
        self.total_errors.fetch_add(1, Ordering::Relaxed);
        self.total_operations.fetch_add(1, Ordering::Relaxed);
    }

    /// 记录交易
    pub fn record_trade(&self, price: u64) {
        self.last_trade_price.store(price, Ordering::Relaxed);
        self.total_trades.fetch_add(1, Ordering::Relaxed);
    }

    /// 更新内存使用量
    pub fn update_memory_usage(&self, bytes: u64) {
        self.memory_usage.store(bytes, Ordering::Relaxed);
    }

    /// 更新活跃价格级别数
    pub fn update_price_levels(&self, count: usize) {
        self.active_price_levels.store(count, Ordering::Relaxed);
    }

    /// 获取当前指标快照
    pub fn get_metrics(&self) -> MatchingEngineMetrics {
        let total_orders = self.total_orders.load(Ordering::Relaxed);
        let total_operations = self.total_operations.load(Ordering::Relaxed);
        let total_errors = self.total_errors.load(Ordering::Relaxed);
        let total_latency_ns = self.total_latency_ns.load(Ordering::Relaxed);
        let latency_samples = self.latency_samples.load(Ordering::Relaxed);
        let max_latency_ns = self.max_latency_ns.load(Ordering::Relaxed);

        let orders_per_second = if total_orders > 0 {
            let uptime = self.start_time.elapsed().as_secs_f64();
            total_orders as f64 / uptime
        } else {
            0.0
        };

        let average_latency_us = if latency_samples > 0 {
            (total_latency_ns / latency_samples as u64) as f64 / 1000.0
        } else {
            0.0
        };

        let p99_latency_us = (max_latency_ns as f64 * 0.99) / 1000.0;

        let error_rate = if total_operations > 0 {
            (total_errors as f64 / total_operations as f64) * 100.0
        } else {
            0.0
        };

        MatchingEngineMetrics {
            total_orders,
            orders_per_second,
            average_latency_us,
            p99_latency_us,
            error_rate,
            memory_usage_bytes: self.memory_usage.load(Ordering::Relaxed),
            active_price_levels: self.active_price_levels.load(Ordering::Relaxed),
            spread: 0, // 需要从OrderBook获取
            last_trade_price: self.last_trade_price.load(Ordering::Relaxed),
            uptime_seconds: self.start_time.elapsed().as_secs(),
        }
    }
}

/// 指标导出器
pub trait MetricsExporter {
    fn export_metrics(&self, metrics: &MatchingEngineMetrics) -> Result<(), String>;
}

/// Prometheus指标导出器
pub struct PrometheusExporter {
    endpoint: String,
}

impl PrometheusExporter {
    pub fn new(endpoint: String) -> Self {
        Self { endpoint }
    }
}

impl MetricsExporter for PrometheusExporter {
    fn export_metrics(&self, metrics: &MatchingEngineMetrics) -> Result<(), String> {
        // 这里实现Prometheus指标导出逻辑
        // 可以使用prometheus crate
        info!("Exporting metrics to Prometheus: {:?}", metrics);
        Ok(())
    }
}

/// JSON指标导出器
pub struct JsonExporter {
    file_path: String,
}

impl JsonExporter {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl MetricsExporter for JsonExporter {
    fn export_metrics(&self, metrics: &MatchingEngineMetrics) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&metrics)
            .map_err(|e| format!("Failed to serialize metrics: {}", e))?;

        std::fs::write(&self.file_path, json)
            .map_err(|e| format!("Failed to write metrics file: {}", e))?;

        Ok(())
    }
}

/// 指标管理器
pub struct MetricsManager {
    collector: Arc<AtomicMetricsCollector>,
    exporters: Vec<Box<dyn MetricsExporter + Send + Sync>>,
    export_interval: Duration,
}

impl MetricsManager {
    pub fn new(export_interval: Duration) -> Self {
        Self {
            collector: Arc::new(AtomicMetricsCollector::new()),
            exporters: Vec::new(),
            export_interval,
        }
    }

    pub fn add_exporter(&mut self, exporter: Box<dyn MetricsExporter + Send + Sync>) {
        self.exporters.push(exporter);
    }

    pub fn get_collector(&self) -> Arc<AtomicMetricsCollector> {
        self.collector.clone()
    }

    /// 启动指标导出循环
    pub async fn start_export_loop(&self) -> Result<(), String> {
        let mut interval = tokio::time::interval(self.export_interval);
        let collector = self.collector.clone();
        let exporters = &self.exporters;

        loop {
            interval.tick().await;

            let metrics = collector.get_metrics();

            for exporter in exporters {
                if let Err(e) = exporter.export_metrics(&metrics) {
                    error!("Failed to export metrics: {}", e);
                }
            }
        }
    }
}

impl Default for AtomicMetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
