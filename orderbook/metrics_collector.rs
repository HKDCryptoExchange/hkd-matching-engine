//! 性能指标收集器
//!
//! 专门收集优化相关的性能指标：SIMD、内存池、批量处理等

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// SIMD 性能指标
#[derive(Debug, Clone)]
pub struct SimdMetrics {
    /// SIMD 操作总数
    pub simd_operations: Arc<AtomicU64>,
    /// 标量回退操作数
    pub scalar_fallback_operations: Arc<AtomicU64>,
    /// SIMD 节省的时间（纳秒）
    pub simd_time_saved_ns: Arc<AtomicU64>,
    /// 平均加速比
    pub avg_speedup_factor: Arc<AtomicU64>, // 乘以 1000 存储
}

impl SimdMetrics {
    pub fn new() -> Self {
        Self {
            simd_operations: Arc::new(AtomicU64::new(0)),
            scalar_fallback_operations: Arc::new(AtomicU64::new(0)),
            simd_time_saved_ns: Arc::new(AtomicU64::new(0)),
            avg_speedup_factor: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 记录 SIMD 操作
    pub fn record_simd_op(&self, time_saved_ns: u64) {
        self.simd_operations.fetch_add(1, Ordering::Relaxed);
        self.simd_time_saved_ns
            .fetch_add(time_saved_ns, Ordering::Relaxed);
    }

    /// 记录标量回退
    pub fn record_scalar_fallback(&self) {
        self.scalar_fallback_operations
            .fetch_add(1, Ordering::Relaxed);
    }

    /// 获取 SIMD 使用率
    pub fn simd_usage_rate(&self) -> f64 {
        let simd = self.simd_operations.load(Ordering::Relaxed) as f64;
        let scalar = self.scalar_fallback_operations.load(Ordering::Relaxed) as f64;
        let total = simd + scalar;

        if total > 0.0 {
            (simd / total) * 100.0
        } else {
            0.0
        }
    }

    /// 获取总节省时间（毫秒）
    pub fn total_time_saved_ms(&self) -> f64 {
        self.simd_time_saved_ns.load(Ordering::Relaxed) as f64 / 1_000_000.0
    }

    /// 获取快照
    pub fn snapshot(&self) -> SimdMetricsSnapshot {
        SimdMetricsSnapshot {
            simd_operations: self.simd_operations.load(Ordering::Relaxed),
            scalar_fallback_operations: self
                .scalar_fallback_operations
                .load(Ordering::Relaxed),
            simd_time_saved_ns: self.simd_time_saved_ns.load(Ordering::Relaxed),
            simd_usage_rate: self.simd_usage_rate(),
            total_time_saved_ms: self.total_time_saved_ms(),
        }
    }
}

impl Default for SimdMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct SimdMetricsSnapshot {
    pub simd_operations: u64,
    pub scalar_fallback_operations: u64,
    pub simd_time_saved_ns: u64,
    pub simd_usage_rate: f64,
    pub total_time_saved_ms: f64,
}

/// 内存池性能指标
#[derive(Debug, Clone)]
pub struct PoolMetrics {
    /// 池子命中次数（成功复用）
    pub pool_hits: Arc<AtomicU64>,
    /// 池子未命中次数（需要新分配）
    pub pool_misses: Arc<AtomicU64>,
    /// 对象复用次数
    pub objects_reused: Arc<AtomicU64>,
    /// 新分配次数
    pub new_allocations: Arc<AtomicU64>,
    /// 节省的分配时间（纳秒）
    pub allocation_time_saved_ns: Arc<AtomicU64>,
}

impl PoolMetrics {
    pub fn new() -> Self {
        Self {
            pool_hits: Arc::new(AtomicU64::new(0)),
            pool_misses: Arc::new(AtomicU64::new(0)),
            objects_reused: Arc::new(AtomicU64::new(0)),
            new_allocations: Arc::new(AtomicU64::new(0)),
            allocation_time_saved_ns: Arc::new(AtomicU64::new(0)),
        }
    }

    /// 记录池子命中
    pub fn record_pool_hit(&self, time_saved_ns: u64) {
        self.pool_hits.fetch_add(1, Ordering::Relaxed);
        self.objects_reused.fetch_add(1, Ordering::Relaxed);
        self.allocation_time_saved_ns
            .fetch_add(time_saved_ns, Ordering::Relaxed);
    }

    /// 记录池子未命中
    pub fn record_pool_miss(&self) {
        self.pool_misses.fetch_add(1, Ordering::Relaxed);
        self.new_allocations.fetch_add(1, Ordering::Relaxed);
    }

    /// 获取命中率
    pub fn hit_rate(&self) -> f64 {
        let hits = self.pool_hits.load(Ordering::Relaxed) as f64;
        let total = hits + self.pool_misses.load(Ordering::Relaxed) as f64;

        if total > 0.0 {
            (hits / total) * 100.0
        } else {
            0.0
        }
    }

    /// 获取节省的分配次数百分比
    pub fn allocation_savings_rate(&self) -> f64 {
        let reused = self.objects_reused.load(Ordering::Relaxed) as f64;
        let new = self.new_allocations.load(Ordering::Relaxed) as f64;
        let total = reused + new;

        if total > 0.0 {
            (reused / total) * 100.0
        } else {
            0.0
        }
    }

    /// 获取快照
    pub fn snapshot(&self) -> PoolMetricsSnapshot {
        PoolMetricsSnapshot {
            pool_hits: self.pool_hits.load(Ordering::Relaxed),
            pool_misses: self.pool_misses.load(Ordering::Relaxed),
            objects_reused: self.objects_reused.load(Ordering::Relaxed),
            new_allocations: self.new_allocations.load(Ordering::Relaxed),
            allocation_time_saved_ns: self.allocation_time_saved_ns.load(Ordering::Relaxed),
            hit_rate: self.hit_rate(),
            allocation_savings_rate: self.allocation_savings_rate(),
        }
    }
}

impl Default for PoolMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct PoolMetricsSnapshot {
    pub pool_hits: u64,
    pub pool_misses: u64,
    pub objects_reused: u64,
    pub new_allocations: u64,
    pub allocation_time_saved_ns: u64,
    pub hit_rate: f64,
    pub allocation_savings_rate: f64,
}

/// 批量处理性能指标
#[derive(Debug, Clone)]
pub struct BatchMetrics {
    /// 批量处理次数
    pub batch_count: Arc<AtomicU64>,
    /// 处理的订单总数
    pub total_orders_processed: Arc<AtomicU64>,
    /// 成功的订单数
    pub successful_orders: Arc<AtomicU64>,
    /// 失败的订单数
    pub failed_orders: Arc<AtomicU64>,
    /// 总处理时间（纳秒）
    pub total_processing_time_ns: Arc<AtomicU64>,
    /// 最大批次大小
    pub max_batch_size: Arc<AtomicUsize>,
    /// 平均批次大小
    pub avg_batch_size: Arc<AtomicUsize>,
}

impl BatchMetrics {
    pub fn new() -> Self {
        Self {
            batch_count: Arc::new(AtomicU64::new(0)),
            total_orders_processed: Arc::new(AtomicU64::new(0)),
            successful_orders: Arc::new(AtomicU64::new(0)),
            failed_orders: Arc::new(AtomicU64::new(0)),
            total_processing_time_ns: Arc::new(AtomicU64::new(0)),
            max_batch_size: Arc::new(AtomicUsize::new(0)),
            avg_batch_size: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// 记录批量处理
    pub fn record_batch(
        &self,
        batch_size: usize,
        successful: usize,
        failed: usize,
        processing_time_ns: u64,
    ) {
        self.batch_count.fetch_add(1, Ordering::Relaxed);
        self.total_orders_processed
            .fetch_add(batch_size as u64, Ordering::Relaxed);
        self.successful_orders
            .fetch_add(successful as u64, Ordering::Relaxed);
        self.failed_orders
            .fetch_add(failed as u64, Ordering::Relaxed);
        self.total_processing_time_ns
            .fetch_add(processing_time_ns, Ordering::Relaxed);

        // 更新最大批次大小
        let mut current_max = self.max_batch_size.load(Ordering::Relaxed);
        while batch_size > current_max {
            match self.max_batch_size.compare_exchange_weak(
                current_max,
                batch_size,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(x) => current_max = x,
            }
        }
    }

    /// 获取成功率
    pub fn success_rate(&self) -> f64 {
        let successful = self.successful_orders.load(Ordering::Relaxed) as f64;
        let total = self.total_orders_processed.load(Ordering::Relaxed) as f64;

        if total > 0.0 {
            (successful / total) * 100.0
        } else {
            0.0
        }
    }

    /// 获取平均 TPS
    pub fn avg_tps(&self) -> f64 {
        let total_orders = self.total_orders_processed.load(Ordering::Relaxed) as f64;
        let total_time_s = self.total_processing_time_ns.load(Ordering::Relaxed) as f64
            / 1_000_000_000.0;

        if total_time_s > 0.0 {
            total_orders / total_time_s
        } else {
            0.0
        }
    }

    /// 获取平均批次大小
    pub fn avg_batch_size(&self) -> f64 {
        let total_orders = self.total_orders_processed.load(Ordering::Relaxed) as f64;
        let batch_count = self.batch_count.load(Ordering::Relaxed) as f64;

        if batch_count > 0.0 {
            total_orders / batch_count
        } else {
            0.0
        }
    }

    /// 获取快照
    pub fn snapshot(&self) -> BatchMetricsSnapshot {
        BatchMetricsSnapshot {
            batch_count: self.batch_count.load(Ordering::Relaxed),
            total_orders_processed: self.total_orders_processed.load(Ordering::Relaxed),
            successful_orders: self.successful_orders.load(Ordering::Relaxed),
            failed_orders: self.failed_orders.load(Ordering::Relaxed),
            total_processing_time_ns: self.total_processing_time_ns.load(Ordering::Relaxed),
            max_batch_size: self.max_batch_size.load(Ordering::Relaxed),
            success_rate: self.success_rate(),
            avg_tps: self.avg_tps(),
            avg_batch_size: self.avg_batch_size(),
        }
    }
}

impl Default for BatchMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct BatchMetricsSnapshot {
    pub batch_count: u64,
    pub total_orders_processed: u64,
    pub successful_orders: u64,
    pub failed_orders: u64,
    pub total_processing_time_ns: u64,
    pub max_batch_size: usize,
    pub success_rate: f64,
    pub avg_tps: f64,
    pub avg_batch_size: f64,
}

/// 综合性能指标收集器
#[derive(Debug, Clone)]
pub struct OptimizationMetricsCollector {
    pub simd: SimdMetrics,
    pub pool: PoolMetrics,
    pub batch: BatchMetrics,
    start_time: Instant,
}

impl OptimizationMetricsCollector {
    pub fn new() -> Self {
        Self {
            simd: SimdMetrics::new(),
            pool: PoolMetrics::new(),
            batch: BatchMetrics::new(),
            start_time: Instant::now(),
        }
    }

    /// 获取运行时间
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    /// 获取综合报告
    pub fn report(&self) -> OptimizationMetricsReport {
        OptimizationMetricsReport {
            simd: self.simd.snapshot(),
            pool: self.pool.snapshot(),
            batch: self.batch.snapshot(),
            uptime_secs: self.uptime().as_secs_f64(),
        }
    }

    /// 打印报告
    pub fn print_report(&self) {
        let report = self.report();

        println!("\n╔═══════════════════════════════════════════════════════════╗");
        println!("║         Matching Engine 优化性能指标报告                  ║");
        println!("╠═══════════════════════════════════════════════════════════╣");
        println!("║ 运行时间: {:.2} 秒", report.uptime_secs);
        println!("╠═══════════════════════════════════════════════════════════╣");
        println!("║ 📊 SIMD 性能指标                                          ║");
        println!("╟───────────────────────────────────────────────────────────╢");
        println!(
            "║   SIMD 操作数:          {:>12}                      ║",
            report.simd.simd_operations
        );
        println!(
            "║   标量回退操作数:       {:>12}                      ║",
            report.simd.scalar_fallback_operations
        );
        println!(
            "║   SIMD 使用率:          {:>11.2}%                    ║",
            report.simd.simd_usage_rate
        );
        println!(
            "║   节省时间:             {:>11.2} ms                  ║",
            report.simd.total_time_saved_ms
        );
        println!("╠═══════════════════════════════════════════════════════════╣");
        println!("║ 💾 内存池性能指标                                         ║");
        println!("╟───────────────────────────────────────────────────────────╢");
        println!(
            "║   池子命中数:           {:>12}                      ║",
            report.pool.pool_hits
        );
        println!(
            "║   池子未命中数:         {:>12}                      ║",
            report.pool.pool_misses
        );
        println!(
            "║   命中率:               {:>11.2}%                    ║",
            report.pool.hit_rate
        );
        println!(
            "║   对象复用数:           {:>12}                      ║",
            report.pool.objects_reused
        );
        println!(
            "║   新分配数:             {:>12}                      ║",
            report.pool.new_allocations
        );
        println!(
            "║   分配节省率:           {:>11.2}%                    ║",
            report.pool.allocation_savings_rate
        );
        println!("╠═══════════════════════════════════════════════════════════╣");
        println!("║ 🚀 批量处理性能指标                                       ║");
        println!("╟───────────────────────────────────────────────────────────╢");
        println!(
            "║   批次数:               {:>12}                      ║",
            report.batch.batch_count
        );
        println!(
            "║   处理订单总数:         {:>12}                      ║",
            report.batch.total_orders_processed
        );
        println!(
            "║   成功订单数:           {:>12}                      ║",
            report.batch.successful_orders
        );
        println!(
            "║   失败订单数:           {:>12}                      ║",
            report.batch.failed_orders
        );
        println!(
            "║   成功率:               {:>11.2}%                    ║",
            report.batch.success_rate
        );
        println!(
            "║   平均 TPS:             {:>11.0}                      ║",
            report.batch.avg_tps
        );
        println!(
            "║   平均批次大小:         {:>11.0}                      ║",
            report.batch.avg_batch_size
        );
        println!(
            "║   最大批次大小:         {:>12}                      ║",
            report.batch.max_batch_size
        );
        println!("╚═══════════════════════════════════════════════════════════╝\n");
    }
}

impl Default for OptimizationMetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct OptimizationMetricsReport {
    pub simd: SimdMetricsSnapshot,
    pub pool: PoolMetricsSnapshot,
    pub batch: BatchMetricsSnapshot,
    pub uptime_secs: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_metrics() {
        let metrics = SimdMetrics::new();

        metrics.record_simd_op(1000);
        metrics.record_simd_op(2000);
        metrics.record_scalar_fallback();

        assert_eq!(metrics.simd_operations.load(Ordering::Relaxed), 2);
        assert_eq!(
            metrics.scalar_fallback_operations.load(Ordering::Relaxed),
            1
        );
        assert!((metrics.simd_usage_rate() - 66.67).abs() < 0.1);
    }

    #[test]
    fn test_pool_metrics() {
        let metrics = PoolMetrics::new();

        metrics.record_pool_hit(500);
        metrics.record_pool_hit(600);
        metrics.record_pool_miss();

        assert_eq!(metrics.pool_hits.load(Ordering::Relaxed), 2);
        assert_eq!(metrics.pool_misses.load(Ordering::Relaxed), 1);
        assert!((metrics.hit_rate() - 66.67).abs() < 0.1);
    }

    #[test]
    fn test_batch_metrics() {
        let metrics = BatchMetrics::new();

        metrics.record_batch(100, 95, 5, 1_000_000);
        metrics.record_batch(200, 190, 10, 2_000_000);

        assert_eq!(metrics.batch_count.load(Ordering::Relaxed), 2);
        assert_eq!(metrics.total_orders_processed.load(Ordering::Relaxed), 300);
        assert_eq!(metrics.successful_orders.load(Ordering::Relaxed), 285);
        assert_eq!(metrics.failed_orders.load(Ordering::Relaxed), 15);
        assert!((metrics.success_rate() - 95.0).abs() < 0.1);
        assert_eq!(metrics.max_batch_size.load(Ordering::Relaxed), 200);
    }
}
