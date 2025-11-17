//! 延迟基准测试
//!
//! 测试各种操作的延迟性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 延迟测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyTestResult {
    pub operation: String,
    pub min_latency_ns: u64,
    pub max_latency_ns: u64,
    pub avg_latency_ns: u64,
    pub p50_latency_ns: u64,
    pub p95_latency_ns: u64,
    pub p99_latency_ns: u64,
    pub p999_latency_ns: u64,
    pub sample_count: usize,
    pub test_duration: Duration,
}

/// 延迟基准测试器
pub struct LatencyBenchmark {
    results: HashMap<String, LatencyTestResult>,
}

impl LatencyBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试订单处理延迟
    pub async fn benchmark_order_processing<F, R>(
        &mut self,
        operation: F,
        iterations: usize,
    ) -> Result<LatencyTestResult, String>
    where
        F: Fn() -> R,
    {
        let mut latencies = Vec::with_capacity(iterations);
        let start_time = Instant::now();

        for _ in 0..iterations {
            let operation_start = Instant::now();
            operation();
            let operation_duration = operation_start.elapsed();
            latencies.push(operation_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let result = self.calculate_latency_stats("order_processing", latencies, test_duration);

        self.results
            .insert("order_processing".to_string(), result.clone());
        Ok(result)
    }

    /// 测试内存分配延迟
    pub async fn benchmark_memory_allocation<F, R>(
        &mut self,
        operation: F,
        iterations: usize,
    ) -> Result<LatencyTestResult, String>
    where
        F: Fn() -> R,
    {
        let mut latencies = Vec::with_capacity(iterations);
        let start_time = Instant::now();

        for _ in 0..iterations {
            let operation_start = Instant::now();
            operation();
            let operation_duration = operation_start.elapsed();
            latencies.push(operation_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let result = self.calculate_latency_stats("memory_allocation", latencies, test_duration);

        self.results
            .insert("memory_allocation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试网络操作延迟
    pub async fn benchmark_network_operation<F, R>(
        &mut self,
        operation: F,
        iterations: usize,
    ) -> Result<LatencyTestResult, String>
    where
        F: Fn() -> R,
    {
        let mut latencies = Vec::with_capacity(iterations);
        let start_time = Instant::now();

        for _ in 0..iterations {
            let operation_start = Instant::now();
            operation();
            let operation_duration = operation_start.elapsed();
            latencies.push(operation_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let result = self.calculate_latency_stats("network_operation", latencies, test_duration);

        self.results
            .insert("network_operation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试SIMD操作延迟
    pub async fn benchmark_simd_operation<F, R>(
        &mut self,
        operation: F,
        iterations: usize,
    ) -> Result<LatencyTestResult, String>
    where
        F: Fn() -> R,
    {
        let mut latencies = Vec::with_capacity(iterations);
        let start_time = Instant::now();

        for _ in 0..iterations {
            let operation_start = Instant::now();
            operation();
            let operation_duration = operation_start.elapsed();
            latencies.push(operation_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let result = self.calculate_latency_stats("simd_operation", latencies, test_duration);

        self.results
            .insert("simd_operation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试数据库操作延迟
    pub async fn benchmark_database_operation<F, R>(
        &mut self,
        operation: F,
        iterations: usize,
    ) -> Result<LatencyTestResult, String>
    where
        F: Fn() -> R,
    {
        let mut latencies = Vec::with_capacity(iterations);
        let start_time = Instant::now();

        for _ in 0..iterations {
            let operation_start = Instant::now();
            operation();
            let operation_duration = operation_start.elapsed();
            latencies.push(operation_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let result = self.calculate_latency_stats("database_operation", latencies, test_duration);

        self.results
            .insert("database_operation".to_string(), result.clone());
        Ok(result)
    }

    /// 计算延迟统计信息
    fn calculate_latency_stats(
        &self,
        operation: &str,
        mut latencies: Vec<u64>,
        test_duration: Duration,
    ) -> LatencyTestResult {
        latencies.sort_unstable();

        let sample_count = latencies.len();
        let min_latency = latencies[0];
        let max_latency = latencies[sample_count - 1];
        let avg_latency = latencies.iter().sum::<u64>() / sample_count as u64;

        let p50_index = (sample_count as f64 * 0.5) as usize;
        let p95_index = (sample_count as f64 * 0.95) as usize;
        let p99_index = (sample_count as f64 * 0.99) as usize;
        let p999_index = (sample_count as f64 * 0.999) as usize;

        LatencyTestResult {
            operation: operation.to_string(),
            min_latency_ns: min_latency,
            max_latency_ns: max_latency,
            avg_latency_ns: avg_latency,
            p50_latency_ns: latencies[p50_index],
            p95_latency_ns: latencies[p95_index],
            p99_latency_ns: latencies[p99_index],
            p999_latency_ns: latencies[p999_index],
            sample_count,
            test_duration,
        }
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, LatencyTestResult> {
        &self.results
    }

    /// 生成延迟报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== 延迟基准测试报告 ===\n\n");

        for (operation, result) in &self.results {
            report.push_str(&format!("操作: {}\n", operation));
            report.push_str(&format!("  最小延迟: {} ns\n", result.min_latency_ns));
            report.push_str(&format!("  最大延迟: {} ns\n", result.max_latency_ns));
            report.push_str(&format!("  平均延迟: {} ns\n", result.avg_latency_ns));
            report.push_str(&format!("  P50延迟: {} ns\n", result.p50_latency_ns));
            report.push_str(&format!("  P95延迟: {} ns\n", result.p95_latency_ns));
            report.push_str(&format!("  P99延迟: {} ns\n", result.p99_latency_ns));
            report.push_str(&format!("  P99.9延迟: {} ns\n", result.p999_latency_ns));
            report.push_str(&format!("  样本数量: {}\n", result.sample_count));
            report.push_str(&format!("  测试时长: {:?}\n\n", result.test_duration));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for LatencyBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
