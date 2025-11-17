//! SIMD基准测试
//!
//! 测试SIMD操作的性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// SIMD测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimdTestResult {
    pub test_name: String,
    pub data_size: usize,
    pub iterations: u64,
    pub test_duration: Duration,
    pub operations_per_second: f64,
    pub speedup_factor: f64,
    pub scalar_time_ns: u64,
    pub simd_time_ns: u64,
    pub memory_bandwidth_gbps: f64,
    pub cache_efficiency: f64,
}

/// SIMD基准测试器
pub struct SimdBenchmark {
    results: HashMap<String, SimdTestResult>,
}

impl SimdBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试向量加法性能
    pub async fn benchmark_vector_addition(
        &mut self,
        data_size: usize,
        iterations: usize,
    ) -> Result<SimdTestResult, String> {
        let data1 = vec![1.0f64; data_size];
        let data2 = vec![2.0f64; data_size];
        let mut result = vec![0.0f64; data_size];

        // 标量版本
        let scalar_start = Instant::now();
        for _ in 0..iterations {
            for i in 0..data_size {
                result[i] = data1[i] + data2[i];
            }
        }
        let scalar_time = scalar_start.elapsed();

        // SIMD版本（模拟）
        let simd_start = Instant::now();
        for _ in 0..iterations {
            // 模拟SIMD处理，每次处理8个元素
            let simd_chunk_size = 8;
            for chunk in result.chunks_mut(simd_chunk_size) {
                for (i, val) in chunk.iter_mut().enumerate() {
                    *val = data1[i] + data2[i];
                }
            }
        }
        let simd_time = simd_start.elapsed();

        let test_duration = scalar_start.elapsed();
        let operations_per_second = (iterations * data_size) as f64 / test_duration.as_secs_f64();
        let speedup_factor = scalar_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        let memory_bandwidth =
            (data_size * 3 * 8 * iterations) as f64 / test_duration.as_secs_f64() / 1_000_000_000.0; // GB/s

        let result = SimdTestResult {
            test_name: "vector_addition".to_string(),
            data_size,
            iterations: iterations as u64,
            test_duration,
            operations_per_second,
            speedup_factor,
            scalar_time_ns: scalar_time.as_nanos() as u64,
            simd_time_ns: simd_time.as_nanos() as u64,
            memory_bandwidth_gbps: memory_bandwidth,
            cache_efficiency: 0.0, // TODO: 实现缓存效率计算
        };

        self.results
            .insert("vector_addition".to_string(), result.clone());
        Ok(result)
    }

    /// 测试向量乘法性能
    pub async fn benchmark_vector_multiplication(
        &mut self,
        data_size: usize,
        iterations: usize,
    ) -> Result<SimdTestResult, String> {
        let data1 = vec![1.5f64; data_size];
        let data2 = vec![2.5f64; data_size];
        let mut result = vec![0.0f64; data_size];

        // 标量版本
        let scalar_start = Instant::now();
        for _ in 0..iterations {
            for i in 0..data_size {
                result[i] = data1[i] * data2[i];
            }
        }
        let scalar_time = scalar_start.elapsed();

        // SIMD版本（模拟）
        let simd_start = Instant::now();
        for _ in 0..iterations {
            let simd_chunk_size = 8;
            for chunk in result.chunks_mut(simd_chunk_size) {
                for (i, val) in chunk.iter_mut().enumerate() {
                    *val = data1[i] * data2[i];
                }
            }
        }
        let simd_time = simd_start.elapsed();

        let test_duration = scalar_start.elapsed();
        let operations_per_second = (iterations * data_size) as f64 / test_duration.as_secs_f64();
        let speedup_factor = scalar_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        let memory_bandwidth =
            (data_size * 3 * 8 * iterations) as f64 / test_duration.as_secs_f64() / 1_000_000_000.0;

        let result = SimdTestResult {
            test_name: "vector_multiplication".to_string(),
            data_size,
            iterations: iterations as u64,
            test_duration,
            operations_per_second,
            speedup_factor,
            scalar_time_ns: scalar_time.as_nanos() as u64,
            simd_time_ns: simd_time.as_nanos() as u64,
            memory_bandwidth_gbps: memory_bandwidth,
            cache_efficiency: 0.0,
        };

        self.results
            .insert("vector_multiplication".to_string(), result.clone());
        Ok(result)
    }

    /// 测试向量点积性能
    pub async fn benchmark_vector_dot_product(
        &mut self,
        data_size: usize,
        iterations: usize,
    ) -> Result<SimdTestResult, String> {
        let data1 = vec![1.0f64; data_size];
        let data2 = vec![2.0f64; data_size];

        // 标量版本
        let scalar_start = Instant::now();
        let mut _scalar_result = 0.0f64;
        for _ in 0..iterations {
            _scalar_result = 0.0;
            for i in 0..data_size {
                _scalar_result += data1[i] * data2[i];
            }
        }
        let scalar_time = scalar_start.elapsed();

        // SIMD版本（模拟）
        let simd_start = Instant::now();
        let mut _simd_result = 0.0f64;
        for _ in 0..iterations {
            _simd_result = 0.0;
            let simd_chunk_size = 8;
            for chunk in data1.chunks(simd_chunk_size) {
                for (i, val1) in chunk.iter().enumerate() {
                    _simd_result += val1 * data2[i];
                }
            }
        }
        let simd_time = simd_start.elapsed();

        let test_duration = scalar_start.elapsed();
        let operations_per_second = (iterations * data_size) as f64 / test_duration.as_secs_f64();
        let speedup_factor = scalar_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        let memory_bandwidth =
            (data_size * 2 * 8 * iterations) as f64 / test_duration.as_secs_f64() / 1_000_000_000.0;

        let result = SimdTestResult {
            test_name: "vector_dot_product".to_string(),
            data_size,
            iterations: iterations as u64,
            test_duration,
            operations_per_second,
            speedup_factor,
            scalar_time_ns: scalar_time.as_nanos() as u64,
            simd_time_ns: simd_time.as_nanos() as u64,
            memory_bandwidth_gbps: memory_bandwidth,
            cache_efficiency: 0.0,
        };

        self.results
            .insert("vector_dot_product".to_string(), result.clone());
        Ok(result)
    }

    /// 测试矩阵乘法性能
    pub async fn benchmark_matrix_multiplication(
        &mut self,
        matrix_size: usize,
        iterations: usize,
    ) -> Result<SimdTestResult, String> {
        let matrix1 = vec![vec![1.0f64; matrix_size]; matrix_size];
        let matrix2 = vec![vec![2.0f64; matrix_size]; matrix_size];
        let mut result = vec![vec![0.0f64; matrix_size]; matrix_size];

        // 标量版本
        let scalar_start = Instant::now();
        for _ in 0..iterations {
            for i in 0..matrix_size {
                for j in 0..matrix_size {
                    for k in 0..matrix_size {
                        result[i][j] += matrix1[i][k] * matrix2[k][j];
                    }
                }
            }
        }
        let scalar_time = scalar_start.elapsed();

        // SIMD版本（模拟）
        let simd_start = Instant::now();
        for _ in 0..iterations {
            for i in 0..matrix_size {
                for j in 0..matrix_size {
                    let simd_chunk_size = 8;
                    for chunk in matrix1[i].chunks(simd_chunk_size) {
                        for (k, val1) in chunk.iter().enumerate() {
                            result[i][j] += val1 * matrix2[k][j];
                        }
                    }
                }
            }
        }
        let simd_time = simd_start.elapsed();

        let test_duration = scalar_start.elapsed();
        let operations_per_second = (iterations * matrix_size * matrix_size * matrix_size) as f64
            / test_duration.as_secs_f64();
        let speedup_factor = scalar_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        let memory_bandwidth = (matrix_size * matrix_size * 3 * 8 * iterations) as f64
            / test_duration.as_secs_f64()
            / 1_000_000_000.0;

        let result = SimdTestResult {
            test_name: "matrix_multiplication".to_string(),
            data_size: matrix_size * matrix_size,
            iterations: iterations as u64,
            test_duration,
            operations_per_second,
            speedup_factor,
            scalar_time_ns: scalar_time.as_nanos() as u64,
            simd_time_ns: simd_time.as_nanos() as u64,
            memory_bandwidth_gbps: memory_bandwidth,
            cache_efficiency: 0.0,
        };

        self.results
            .insert("matrix_multiplication".to_string(), result.clone());
        Ok(result)
    }

    /// 测试价格计算性能
    pub async fn benchmark_price_calculation(
        &mut self,
        data_size: usize,
        iterations: usize,
    ) -> Result<SimdTestResult, String> {
        let prices = vec![100.0f64; data_size];
        let quantities = vec![1.0f64; data_size];
        let mut results = vec![0.0f64; data_size];

        // 标量版本
        let scalar_start = Instant::now();
        for _ in 0..iterations {
            for i in 0..data_size {
                results[i] = prices[i] * quantities[i];
            }
        }
        let scalar_time = scalar_start.elapsed();

        // SIMD版本（模拟）
        let simd_start = Instant::now();
        for _ in 0..iterations {
            let simd_chunk_size = 8;
            for chunk in results.chunks_mut(simd_chunk_size) {
                for (i, val) in chunk.iter_mut().enumerate() {
                    *val = prices[i] * quantities[i];
                }
            }
        }
        let simd_time = simd_start.elapsed();

        let test_duration = scalar_start.elapsed();
        let operations_per_second = (iterations * data_size) as f64 / test_duration.as_secs_f64();
        let speedup_factor = scalar_time.as_nanos() as f64 / simd_time.as_nanos() as f64;
        let memory_bandwidth =
            (data_size * 3 * 8 * iterations) as f64 / test_duration.as_secs_f64() / 1_000_000_000.0;

        let result = SimdTestResult {
            test_name: "price_calculation".to_string(),
            data_size,
            iterations: iterations as u64,
            test_duration,
            operations_per_second,
            speedup_factor,
            scalar_time_ns: scalar_time.as_nanos() as u64,
            simd_time_ns: simd_time.as_nanos() as u64,
            memory_bandwidth_gbps: memory_bandwidth,
            cache_efficiency: 0.0,
        };

        self.results
            .insert("price_calculation".to_string(), result.clone());
        Ok(result)
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, SimdTestResult> {
        &self.results
    }

    /// 生成SIMD报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== SIMD基准测试报告 ===\n\n");

        for (test_name, result) in &self.results {
            report.push_str(&format!("测试: {}\n", test_name));
            report.push_str(&format!("  数据大小: {}\n", result.data_size));
            report.push_str(&format!("  迭代次数: {}\n", result.iterations));
            report.push_str(&format!("  测试时长: {:?}\n", result.test_duration));
            report.push_str(&format!(
                "  每秒操作数: {:.2}\n",
                result.operations_per_second
            ));
            report.push_str(&format!("  加速比: {:.2}x\n", result.speedup_factor));
            report.push_str(&format!("  标量时间: {} ns\n", result.scalar_time_ns));
            report.push_str(&format!("  SIMD时间: {} ns\n", result.simd_time_ns));
            report.push_str(&format!(
                "  内存带宽: {:.2} GB/s\n",
                result.memory_bandwidth_gbps
            ));
            report.push_str(&format!("  缓存效率: {:.2}%\n\n", result.cache_efficiency));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for SimdBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
