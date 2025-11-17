//! 吞吐量基准测试
//!
//! 测试系统的吞吐量性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 吞吐量测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThroughputTestResult {
    pub operation: String,
    pub total_operations: u64,
    pub test_duration: Duration,
    pub operations_per_second: f64,
    pub operations_per_millisecond: f64,
    pub operations_per_microsecond: f64,
    pub peak_throughput: f64,
    pub sustained_throughput: f64,
    pub cpu_usage_percent: f64,
    pub memory_usage_mb: f64,
}

/// 吞吐量基准测试器
pub struct ThroughputBenchmark {
    results: HashMap<String, ThroughputTestResult>,
}

impl ThroughputBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试订单处理吞吐量
    pub async fn benchmark_order_processing_throughput<F, R>(
        &mut self,
        operation: F,
        duration: Duration,
        batch_size: usize,
    ) -> Result<ThroughputTestResult, String>
    where
        F: Fn() -> R,
    {
        let start_time = Instant::now();
        let mut total_operations = 0u64;
        let mut peak_throughput = 0.0;
        let mut throughput_samples = Vec::new();

        while start_time.elapsed() < duration {
            let batch_start = Instant::now();

            for _ in 0..batch_size {
                operation();
                total_operations += 1;
            }

            let batch_duration = batch_start.elapsed();
            let batch_throughput = batch_size as f64 / batch_duration.as_secs_f64();
            throughput_samples.push(batch_throughput);

            if batch_throughput > peak_throughput {
                peak_throughput = batch_throughput;
            }
        }

        let test_duration = start_time.elapsed();
        let operations_per_second = total_operations as f64 / test_duration.as_secs_f64();
        let operations_per_millisecond = operations_per_second / 1000.0;
        let operations_per_microsecond = operations_per_second / 1_000_000.0;

        // 计算持续吞吐量（去除前10%和后10%的样本）
        let mut sorted_samples = throughput_samples.clone();
        sorted_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let trim_count = (sorted_samples.len() as f64 * 0.1) as usize;
        let sustained_samples = &sorted_samples[trim_count..sorted_samples.len() - trim_count];
        let sustained_throughput = if sustained_samples.is_empty() {
            operations_per_second
        } else {
            sustained_samples.iter().sum::<f64>() / sustained_samples.len() as f64
        };

        let result = ThroughputTestResult {
            operation: "order_processing".to_string(),
            total_operations,
            test_duration,
            operations_per_second,
            operations_per_millisecond,
            operations_per_microsecond,
            peak_throughput,
            sustained_throughput,
            cpu_usage_percent: 0.0, // TODO: 实现CPU使用率监控
            memory_usage_mb: 0.0,   // TODO: 实现内存使用率监控
        };

        self.results
            .insert("order_processing".to_string(), result.clone());
        Ok(result)
    }

    /// 测试内存分配吞吐量
    pub async fn benchmark_memory_allocation_throughput<F, R>(
        &mut self,
        operation: F,
        duration: Duration,
        batch_size: usize,
    ) -> Result<ThroughputTestResult, String>
    where
        F: Fn() -> R,
    {
        let start_time = Instant::now();
        let mut total_operations = 0u64;
        let mut peak_throughput = 0.0;
        let mut throughput_samples = Vec::new();

        while start_time.elapsed() < duration {
            let batch_start = Instant::now();

            for _ in 0..batch_size {
                operation();
                total_operations += 1;
            }

            let batch_duration = batch_start.elapsed();
            let batch_throughput = batch_size as f64 / batch_duration.as_secs_f64();
            throughput_samples.push(batch_throughput);

            if batch_throughput > peak_throughput {
                peak_throughput = batch_throughput;
            }
        }

        let test_duration = start_time.elapsed();
        let operations_per_second = total_operations as f64 / test_duration.as_secs_f64();
        let operations_per_millisecond = operations_per_second / 1000.0;
        let operations_per_microsecond = operations_per_second / 1_000_000.0;

        let mut sorted_samples = throughput_samples.clone();
        sorted_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let trim_count = (sorted_samples.len() as f64 * 0.1) as usize;
        let sustained_samples = &sorted_samples[trim_count..sorted_samples.len() - trim_count];
        let sustained_throughput = if sustained_samples.is_empty() {
            operations_per_second
        } else {
            sustained_samples.iter().sum::<f64>() / sustained_samples.len() as f64
        };

        let result = ThroughputTestResult {
            operation: "memory_allocation".to_string(),
            total_operations,
            test_duration,
            operations_per_second,
            operations_per_millisecond,
            operations_per_microsecond,
            peak_throughput,
            sustained_throughput,
            cpu_usage_percent: 0.0,
            memory_usage_mb: 0.0,
        };

        self.results
            .insert("memory_allocation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试网络操作吞吐量
    pub async fn benchmark_network_throughput<F, R>(
        &mut self,
        operation: F,
        duration: Duration,
        batch_size: usize,
    ) -> Result<ThroughputTestResult, String>
    where
        F: Fn() -> R,
    {
        let start_time = Instant::now();
        let mut total_operations = 0u64;
        let mut peak_throughput = 0.0;
        let mut throughput_samples = Vec::new();

        while start_time.elapsed() < duration {
            let batch_start = Instant::now();

            for _ in 0..batch_size {
                operation();
                total_operations += 1;
            }

            let batch_duration = batch_start.elapsed();
            let batch_throughput = batch_size as f64 / batch_duration.as_secs_f64();
            throughput_samples.push(batch_throughput);

            if batch_throughput > peak_throughput {
                peak_throughput = batch_throughput;
            }
        }

        let test_duration = start_time.elapsed();
        let operations_per_second = total_operations as f64 / test_duration.as_secs_f64();
        let operations_per_millisecond = operations_per_second / 1000.0;
        let operations_per_microsecond = operations_per_second / 1_000_000.0;

        let mut sorted_samples = throughput_samples.clone();
        sorted_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let trim_count = (sorted_samples.len() as f64 * 0.1) as usize;
        let sustained_samples = &sorted_samples[trim_count..sorted_samples.len() - trim_count];
        let sustained_throughput = if sustained_samples.is_empty() {
            operations_per_second
        } else {
            sustained_samples.iter().sum::<f64>() / sustained_samples.len() as f64
        };

        let result = ThroughputTestResult {
            operation: "network_operation".to_string(),
            total_operations,
            test_duration,
            operations_per_second,
            operations_per_millisecond,
            operations_per_microsecond,
            peak_throughput,
            sustained_throughput,
            cpu_usage_percent: 0.0,
            memory_usage_mb: 0.0,
        };

        self.results
            .insert("network_operation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试SIMD操作吞吐量
    pub async fn benchmark_simd_throughput<F, R>(
        &mut self,
        operation: F,
        duration: Duration,
        batch_size: usize,
    ) -> Result<ThroughputTestResult, String>
    where
        F: Fn() -> R,
    {
        let start_time = Instant::now();
        let mut total_operations = 0u64;
        let mut peak_throughput = 0.0;
        let mut throughput_samples = Vec::new();

        while start_time.elapsed() < duration {
            let batch_start = Instant::now();

            for _ in 0..batch_size {
                operation();
                total_operations += 1;
            }

            let batch_duration = batch_start.elapsed();
            let batch_throughput = batch_size as f64 / batch_duration.as_secs_f64();
            throughput_samples.push(batch_throughput);

            if batch_throughput > peak_throughput {
                peak_throughput = batch_throughput;
            }
        }

        let test_duration = start_time.elapsed();
        let operations_per_second = total_operations as f64 / test_duration.as_secs_f64();
        let operations_per_millisecond = operations_per_second / 1000.0;
        let operations_per_microsecond = operations_per_second / 1_000_000.0;

        let mut sorted_samples = throughput_samples.clone();
        sorted_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let trim_count = (sorted_samples.len() as f64 * 0.1) as usize;
        let sustained_samples = &sorted_samples[trim_count..sorted_samples.len() - trim_count];
        let sustained_throughput = if sustained_samples.is_empty() {
            operations_per_second
        } else {
            sustained_samples.iter().sum::<f64>() / sustained_samples.len() as f64
        };

        let result = ThroughputTestResult {
            operation: "simd_operation".to_string(),
            total_operations,
            test_duration,
            operations_per_second,
            operations_per_millisecond,
            operations_per_microsecond,
            peak_throughput,
            sustained_throughput,
            cpu_usage_percent: 0.0,
            memory_usage_mb: 0.0,
        };

        self.results
            .insert("simd_operation".to_string(), result.clone());
        Ok(result)
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, ThroughputTestResult> {
        &self.results
    }

    /// 生成吞吐量报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== 吞吐量基准测试报告 ===\n\n");

        for (operation, result) in &self.results {
            report.push_str(&format!("操作: {}\n", operation));
            report.push_str(&format!("  总操作数: {}\n", result.total_operations));
            report.push_str(&format!("  测试时长: {:?}\n", result.test_duration));
            report.push_str(&format!(
                "  每秒操作数: {:.2}\n",
                result.operations_per_second
            ));
            report.push_str(&format!(
                "  每毫秒操作数: {:.2}\n",
                result.operations_per_millisecond
            ));
            report.push_str(&format!(
                "  每微秒操作数: {:.2}\n",
                result.operations_per_microsecond
            ));
            report.push_str(&format!(
                "  峰值吞吐量: {:.2} ops/s\n",
                result.peak_throughput
            ));
            report.push_str(&format!(
                "  持续吞吐量: {:.2} ops/s\n",
                result.sustained_throughput
            ));
            report.push_str(&format!("  CPU使用率: {:.2}%\n", result.cpu_usage_percent));
            report.push_str(&format!("  内存使用: {:.2} MB\n\n", result.memory_usage_mb));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for ThroughputBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
