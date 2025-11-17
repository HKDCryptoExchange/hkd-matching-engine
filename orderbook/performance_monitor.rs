//! 性能监控模块
//!
//! 提供TPS、延迟、错误率等性能指标的实时监控

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;

/// 性能指标类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricType {
    /// 计数器
    Counter,
    /// 仪表盘
    Gauge,
    /// 直方图
    Histogram,
    /// 时间序列
    TimeSeries,
}

/// 性能指标数据点
#[derive(Debug, Clone)]
pub struct MetricDataPoint {
    /// 指标名称
    pub name: String,
    /// 指标类型
    pub metric_type: MetricType,
    /// 指标值
    pub value: f64,
    /// 时间戳（毫秒）
    pub timestamp: u64,
    /// 标签
    pub labels: Vec<MetricLabel>,
    /// 元数据
    pub metadata: std::collections::HashMap<String, String>,
}

/// 指标标签
#[derive(Debug, Clone, PartialEq)]
pub struct MetricLabel {
    pub key: String,
    pub value: String,
}

/// 延迟统计
#[derive(Debug, Clone)]
pub struct LatencyStats {
    /// 最小延迟（微秒）
    pub min_us: u64,
    /// 最大延迟（微秒）
    pub max_us: u64,
    /// 平均延迟（微秒）
    pub avg_us: f64,
    /// P50延迟（微秒）
    pub p50_us: u64,
    /// P90延迟（微秒）
    pub p90_us: u64,
    /// P95延迟（微秒）
    pub p95_us: u64,
    /// P99延迟（微秒）
    pub p99_us: u64,
    /// 样本数量
    pub sample_count: usize,
}

/// TPS统计
#[derive(Debug, Clone)]
pub struct TpsStats {
    /// 当前TPS
    pub current_tps: f64,
    /// 平均TPS
    pub avg_tps: f64,
    /// 最大TPS
    pub max_tps: f64,
    /// 最小TPS
    pub min_tps: f64,
    /// 总操作数
    pub total_operations: u64,
    /// 时间窗口（秒）
    pub time_window_secs: f64,
}

/// 错误率统计
#[derive(Debug, Clone)]
pub struct ErrorRateStats {
    /// 当前错误率（百分比）
    pub current_error_rate: f64,
    /// 平均错误率（百分比）
    pub avg_error_rate: f64,
    /// 总错误数
    pub total_errors: u64,
    /// 总请求数
    pub total_requests: u64,
    /// 错误类型分布
    pub error_type_distribution: std::collections::HashMap<String, u64>,
}

/// 性能监控器
pub struct PerformanceMonitor {
    /// 操作计数器
    operation_counter: AtomicU64,
    /// 错误计数器
    error_counter: AtomicU64,
    /// 延迟样本
    latency_samples: Arc<RwLock<VecDeque<u64>>>,
    /// 最大样本数
    max_samples: usize,
    /// 时间窗口开始时间
    window_start: Arc<RwLock<Instant>>,
    /// 历史TPS数据
    tps_history: Arc<RwLock<VecDeque<f64>>>,
    /// 历史错误率数据
    error_rate_history: Arc<RwLock<VecDeque<f64>>>,
    /// 错误类型计数器
    error_type_counters: Arc<RwLock<std::collections::HashMap<String, AtomicU64>>>,
    /// 监控是否启用
    enabled: AtomicUsize,
}

impl PerformanceMonitor {
    /// 创建新的性能监控器
    pub fn new(max_samples: usize) -> Self {
        Self {
            operation_counter: AtomicU64::new(0),
            error_counter: AtomicU64::new(0),
            latency_samples: Arc::new(RwLock::new(VecDeque::with_capacity(max_samples))),
            max_samples,
            window_start: Arc::new(RwLock::new(Instant::now())),
            tps_history: Arc::new(RwLock::new(VecDeque::with_capacity(100))),
            error_rate_history: Arc::new(RwLock::new(VecDeque::with_capacity(100))),
            error_type_counters: Arc::new(RwLock::new(std::collections::HashMap::new())),
            enabled: AtomicUsize::new(1),
        }
    }

    /// 记录操作
    pub fn record_operation(&self) {
        if self.is_enabled() {
            self.operation_counter.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// 记录错误
    pub async fn record_error(&self, error_type: &str) {
        if self.is_enabled() {
            self.error_counter.fetch_add(1, Ordering::Relaxed);

            // 记录错误类型
            {
                let mut counters = self.error_type_counters.write().await;
                let counter = counters
                    .entry(error_type.to_string())
                    .or_insert_with(|| AtomicU64::new(0));
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// 记录延迟
    pub async fn record_latency(&self, latency_us: u64) {
        if self.is_enabled() {
            {
                let mut samples = self.latency_samples.write().await;
                samples.push_back(latency_us);

                // 保持样本数量在限制内
                while samples.len() > self.max_samples {
                    samples.pop_front();
                }
            }
        }
    }

    /// 获取当前TPS
    pub async fn get_current_tps(&self) -> f64 {
        let operations = self.operation_counter.load(Ordering::Relaxed);
        let window_start = *self.window_start.read().await;
        let elapsed = window_start.elapsed().as_secs_f64();

        if elapsed > 0.0 {
            operations as f64 / elapsed
        } else {
            0.0
        }
    }

    /// 获取TPS统计
    pub async fn get_tps_stats(&self) -> TpsStats {
        let current_tps = self.get_current_tps().await;
        let total_operations = self.operation_counter.load(Ordering::Relaxed);
        let window_start = *self.window_start.read().await;
        let time_window_secs = window_start.elapsed().as_secs_f64();

        let mut tps_history = self.tps_history.write().await;
        tps_history.push_back(current_tps);

        // 保持历史数据在合理范围内
        while tps_history.len() > 100 {
            tps_history.pop_front();
        }

        let avg_tps = if !tps_history.is_empty() {
            tps_history.iter().sum::<f64>() / tps_history.len() as f64
        } else {
            0.0
        };

        let max_tps: f64 = tps_history.iter().fold(0.0, |acc, &x| acc.max(x));
        let min_tps = tps_history.iter().fold(f64::INFINITY, |acc, &x| acc.min(x));

        TpsStats {
            current_tps,
            avg_tps,
            max_tps: if max_tps.is_finite() { max_tps } else { 0.0 },
            min_tps: if min_tps.is_finite() { min_tps } else { 0.0 },
            total_operations,
            time_window_secs,
        }
    }

    /// 获取延迟统计
    pub async fn get_latency_stats(&self) -> LatencyStats {
        let samples = self.latency_samples.read().await;

        if samples.is_empty() {
            return LatencyStats {
                min_us: 0,
                max_us: 0,
                avg_us: 0.0,
                p50_us: 0,
                p90_us: 0,
                p95_us: 0,
                p99_us: 0,
                sample_count: 0,
            };
        }

        let mut sorted_samples: Vec<u64> = samples.iter().cloned().collect();
        sorted_samples.sort_unstable();

        let sample_count = sorted_samples.len();
        let min_us = sorted_samples[0];
        let max_us = sorted_samples[sample_count - 1];
        let avg_us = sorted_samples.iter().sum::<u64>() as f64 / sample_count as f64;

        let p50_us = sorted_samples[sample_count * 50 / 100];
        let p90_us = sorted_samples[sample_count * 90 / 100];
        let p95_us = sorted_samples[sample_count * 95 / 100];
        let p99_us = sorted_samples[sample_count * 99 / 100];

        LatencyStats {
            min_us,
            max_us,
            avg_us,
            p50_us,
            p90_us,
            p95_us,
            p99_us,
            sample_count,
        }
    }

    /// 获取错误率统计
    pub async fn get_error_rate_stats(&self) -> ErrorRateStats {
        let total_errors = self.error_counter.load(Ordering::Relaxed);
        let total_requests = self.operation_counter.load(Ordering::Relaxed);

        let current_error_rate = if total_requests > 0 {
            (total_errors as f64 / total_requests as f64) * 100.0
        } else {
            0.0
        };

        let mut error_rate_history = self.error_rate_history.write().await;
        error_rate_history.push_back(current_error_rate);

        // 保持历史数据在合理范围内
        while error_rate_history.len() > 100 {
            error_rate_history.pop_front();
        }

        let avg_error_rate = if !error_rate_history.is_empty() {
            error_rate_history.iter().sum::<f64>() / error_rate_history.len() as f64
        } else {
            0.0
        };

        // 获取错误类型分布
        let mut error_type_distribution = std::collections::HashMap::new();
        {
            let counters = self.error_type_counters.read().await;
            for (error_type, counter) in counters.iter() {
                error_type_distribution.insert(error_type.clone(), counter.load(Ordering::Relaxed));
            }
        }

        ErrorRateStats {
            current_error_rate,
            avg_error_rate,
            total_errors,
            total_requests,
            error_type_distribution,
        }
    }

    /// 重置监控器
    pub async fn reset(&self) {
        self.operation_counter.store(0, Ordering::Relaxed);
        self.error_counter.store(0, Ordering::Relaxed);

        {
            let mut samples = self.latency_samples.write().await;
            samples.clear();
        }

        {
            let mut window_start = self.window_start.write().await;
            *window_start = Instant::now();
        }

        {
            let mut tps_history = self.tps_history.write().await;
            tps_history.clear();
        }

        {
            let mut error_rate_history = self.error_rate_history.write().await;
            error_rate_history.clear();
        }

        {
            let mut counters = self.error_type_counters.write().await;
            counters.clear();
        }
    }

    /// 启用监控
    pub fn enable(&self) {
        self.enabled.store(1, Ordering::Relaxed);
    }

    /// 禁用监控
    pub fn disable(&self) {
        self.enabled.store(0, Ordering::Relaxed);
    }

    /// 检查监控是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed) == 1
    }

    /// 获取性能报告
    pub async fn get_performance_report(&self) -> PerformanceReport {
        let tps_stats = self.get_tps_stats().await;
        let latency_stats = self.get_latency_stats().await;
        let error_rate_stats = self.get_error_rate_stats().await;

        PerformanceReport {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            tps_stats,
            latency_stats,
            error_rate_stats,
        }
    }
}

/// 性能报告
#[derive(Debug, Clone)]
pub struct PerformanceReport {
    /// 报告时间戳
    pub timestamp: u64,
    /// TPS统计
    pub tps_stats: TpsStats,
    /// 延迟统计
    pub latency_stats: LatencyStats,
    /// 错误率统计
    pub error_rate_stats: ErrorRateStats,
}

impl PerformanceReport {
    /// 打印性能报告
    pub fn print(&self) {
        println!(
            "📊 性能报告 - {}",
            chrono::DateTime::from_timestamp(self.timestamp as i64, 0)
                .unwrap()
                .format("%Y-%m-%d %H:%M:%S")
        );
        println!("{}", "=".repeat(60));

        // TPS统计
        println!("🚀 TPS统计:");
        println!("   当前TPS: {:.2}", self.tps_stats.current_tps);
        println!("   平均TPS: {:.2}", self.tps_stats.avg_tps);
        println!("   最大TPS: {:.2}", self.tps_stats.max_tps);
        println!("   最小TPS: {:.2}", self.tps_stats.min_tps);
        println!("   总操作数: {}", self.tps_stats.total_operations);
        println!("   时间窗口: {:.2}秒", self.tps_stats.time_window_secs);

        // 延迟统计
        println!("\n⏱️ 延迟统计:");
        println!("   最小延迟: {}µs", self.latency_stats.min_us);
        println!("   最大延迟: {}µs", self.latency_stats.max_us);
        println!("   平均延迟: {:.2}µs", self.latency_stats.avg_us);
        println!("   P50延迟: {}µs", self.latency_stats.p50_us);
        println!("   P90延迟: {}µs", self.latency_stats.p90_us);
        println!("   P95延迟: {}µs", self.latency_stats.p95_us);
        println!("   P99延迟: {}µs", self.latency_stats.p99_us);
        println!("   样本数量: {}", self.latency_stats.sample_count);

        // 错误率统计
        println!("\n❌ 错误率统计:");
        println!(
            "   当前错误率: {:.4}%",
            self.error_rate_stats.current_error_rate
        );
        println!(
            "   平均错误率: {:.4}%",
            self.error_rate_stats.avg_error_rate
        );
        println!("   总错误数: {}", self.error_rate_stats.total_errors);
        println!("   总请求数: {}", self.error_rate_stats.total_requests);

        if !self.error_rate_stats.error_type_distribution.is_empty() {
            println!("   错误类型分布:");
            for (error_type, count) in &self.error_rate_stats.error_type_distribution {
                println!("     {}: {}", error_type, count);
            }
        }

        println!("{}", "=".repeat(60));
    }
}

/// 性能监控器构建器
pub struct PerformanceMonitorBuilder {
    max_samples: usize,
    enabled: bool,
}

impl PerformanceMonitorBuilder {
    pub fn new() -> Self {
        Self {
            max_samples: 10000,
            enabled: true,
        }
    }

    pub fn max_samples(mut self, max_samples: usize) -> Self {
        self.max_samples = max_samples;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn build(self) -> PerformanceMonitor {
        let monitor = PerformanceMonitor::new(self.max_samples);
        if !self.enabled {
            monitor.disable();
        }
        monitor
    }
}

impl Default for PerformanceMonitorBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, Duration};

    #[tokio::test]
    async fn test_performance_monitor() {
        let monitor = PerformanceMonitor::new(1000);

        // 记录一些操作
        for _ in 0..100 {
            monitor.record_operation();
        }

        // 记录一些错误
        for _ in 0..5 {
            monitor.record_error("validation_error");
        }

        // 记录一些延迟
        for latency in 100..200 {
            monitor.record_latency(latency).await;
        }

        // 等待一小段时间
        sleep(Duration::from_millis(100)).await;

        // 获取统计信息
        let tps_stats = monitor.get_tps_stats().await;
        let latency_stats = monitor.get_latency_stats().await;
        let error_rate_stats = monitor.get_error_rate_stats().await;

        assert_eq!(tps_stats.total_operations, 100);
        assert_eq!(error_rate_stats.total_errors, 5);
        assert_eq!(latency_stats.sample_count, 100);
        assert!(tps_stats.current_tps > 0.0);
    }

    #[tokio::test]
    async fn test_performance_report() {
        let monitor = PerformanceMonitor::new(1000);

        // 记录一些数据
        for _ in 0..50 {
            monitor.record_operation();
        }

        for _ in 0..2 {
            monitor.record_error("test_error");
        }

        for latency in 50..150 {
            monitor.record_latency(latency).await;
        }

        sleep(Duration::from_millis(50)).await;

        let report = monitor.get_performance_report().await;
        report.print();

        assert!(report.tps_stats.current_tps > 0.0);
        assert!(report.latency_stats.avg_us > 0.0);
        assert!(report.error_rate_stats.current_error_rate > 0.0);
    }
}
