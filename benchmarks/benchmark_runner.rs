//! 基准测试运行器
//!
//! 统一运行和管理所有基准测试

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::{error, info};

use super::{
    LatencyBenchmark, MemoryBenchmark, NetworkBenchmark, OrderMatchingBenchmark, SimdBenchmark,
    StressTest, ThroughputBenchmark,
};

/// 基准测试配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub latency_iterations: usize,
    pub throughput_duration: Duration,
    pub throughput_batch_size: usize,
    pub memory_iterations: usize,
    pub network_iterations: usize,
    pub simd_data_size: usize,
    pub simd_iterations: usize,
    pub order_matching_count: usize,
    pub stress_duration: Duration,
    pub stress_concurrency: usize,
    pub enable_latency_tests: bool,
    pub enable_throughput_tests: bool,
    pub enable_memory_tests: bool,
    pub enable_network_tests: bool,
    pub enable_simd_tests: bool,
    pub enable_order_matching_tests: bool,
    pub enable_stress_tests: bool,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            latency_iterations: 10000,
            throughput_duration: Duration::from_secs(30),
            throughput_batch_size: 100,
            memory_iterations: 1000,
            network_iterations: 1000,
            simd_data_size: 1000,
            simd_iterations: 1000,
            order_matching_count: 10000,
            stress_duration: Duration::from_secs(60),
            stress_concurrency: 10,
            enable_latency_tests: true,
            enable_throughput_tests: true,
            enable_memory_tests: true,
            enable_network_tests: true,
            enable_simd_tests: true,
            enable_order_matching_tests: true,
            enable_stress_tests: true,
        }
    }
}

/// 基准测试结果汇总
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkSummary {
    pub total_tests: usize,
    pub successful_tests: usize,
    pub failed_tests: usize,
    pub total_duration: Duration,
    pub latency_results: HashMap<String, String>,
    pub throughput_results: HashMap<String, String>,
    pub memory_results: HashMap<String, String>,
    pub network_results: HashMap<String, String>,
    pub simd_results: HashMap<String, String>,
    pub order_matching_results: HashMap<String, String>,
    pub stress_test_results: HashMap<String, String>,
}

/// 基准测试运行器
pub struct BenchmarkRunner {
    config: BenchmarkConfig,
    latency_benchmark: LatencyBenchmark,
    throughput_benchmark: ThroughputBenchmark,
    memory_benchmark: MemoryBenchmark,
    network_benchmark: NetworkBenchmark,
    simd_benchmark: SimdBenchmark,
    order_matching_benchmark: OrderMatchingBenchmark,
    stress_test: StressTest,
}

impl BenchmarkRunner {
    pub fn new(config: BenchmarkConfig) -> Self {
        Self {
            latency_benchmark: LatencyBenchmark::new(),
            throughput_benchmark: ThroughputBenchmark::new(),
            memory_benchmark: MemoryBenchmark::new(),
            network_benchmark: NetworkBenchmark::new(),
            simd_benchmark: SimdBenchmark::new(),
            order_matching_benchmark: OrderMatchingBenchmark::new(),
            stress_test: StressTest::new(),
            config,
        }
    }

    /// 运行所有基准测试
    pub async fn run_all_benchmarks(&mut self) -> Result<BenchmarkSummary, String> {
        let start_time = Instant::now();
        let mut total_tests = 0;
        let mut successful_tests = 0;
        let mut failed_tests = 0;

        info!("开始运行基准测试...");

        // 运行延迟测试
        if self.config.enable_latency_tests {
            info!("运行延迟基准测试...");
            total_tests += 5; // 5个延迟测试

            if let Err(e) = self.run_latency_tests().await {
                error!("延迟测试失败: {}", e);
                failed_tests += 5;
            } else {
                successful_tests += 5;
            }
        }

        // 运行吞吐量测试
        if self.config.enable_throughput_tests {
            info!("运行吞吐量基准测试...");
            total_tests += 4; // 4个吞吐量测试

            if let Err(e) = self.run_throughput_tests().await {
                error!("吞吐量测试失败: {}", e);
                failed_tests += 4;
            } else {
                successful_tests += 4;
            }
        }

        // 运行内存测试
        if self.config.enable_memory_tests {
            info!("运行内存基准测试...");
            total_tests += 5; // 5个内存测试

            if let Err(e) = self.run_memory_tests().await {
                error!("内存测试失败: {}", e);
                failed_tests += 5;
            } else {
                successful_tests += 5;
            }
        }

        // 运行网络测试
        if self.config.enable_network_tests {
            info!("运行网络基准测试...");
            total_tests += 4; // 4个网络测试

            if let Err(e) = self.run_network_tests().await {
                error!("网络测试失败: {}", e);
                failed_tests += 4;
            } else {
                successful_tests += 4;
            }
        }

        // 运行SIMD测试
        if self.config.enable_simd_tests {
            info!("运行SIMD基准测试...");
            total_tests += 5; // 5个SIMD测试

            if let Err(e) = self.run_simd_tests().await {
                error!("SIMD测试失败: {}", e);
                failed_tests += 5;
            } else {
                successful_tests += 5;
            }
        }

        // 运行订单匹配测试
        if self.config.enable_order_matching_tests {
            info!("运行订单匹配基准测试...");
            total_tests += 5; // 5个订单匹配测试

            if let Err(e) = self.run_order_matching_tests().await {
                error!("订单匹配测试失败: {}", e);
                failed_tests += 5;
            } else {
                successful_tests += 5;
            }
        }

        // 运行压力测试
        if self.config.enable_stress_tests {
            info!("运行压力测试...");
            total_tests += 5; // 5个压力测试

            if let Err(e) = self.run_stress_tests().await {
                error!("压力测试失败: {}", e);
                failed_tests += 5;
            } else {
                successful_tests += 5;
            }
        }

        let total_duration = start_time.elapsed();
        info!("基准测试完成，总时长: {:?}", total_duration);

        Ok(BenchmarkSummary {
            total_tests,
            successful_tests,
            failed_tests,
            total_duration,
            latency_results: self
                .latency_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            throughput_results: self
                .throughput_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            memory_results: self
                .memory_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            network_results: self
                .network_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            simd_results: self
                .simd_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            order_matching_results: self
                .order_matching_benchmark
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
            stress_test_results: self
                .stress_test
                .get_results()
                .keys()
                .map(|k| (k.clone(), "completed".to_string()))
                .collect(),
        })
    }

    /// 运行延迟测试
    async fn run_latency_tests(&mut self) -> Result<(), String> {
        // 订单处理延迟测试
        self.latency_benchmark
            .benchmark_order_processing(
                || {
                    // 模拟订单处理
                    let _order = vec![0u8; 1024];
                },
                self.config.latency_iterations,
            )
            .await?;

        // 内存分配延迟测试
        self.latency_benchmark
            .benchmark_memory_allocation(
                || {
                    let _data = vec![0u8; 1024];
                },
                self.config.latency_iterations,
            )
            .await?;

        // 网络操作延迟测试
        self.latency_benchmark
            .benchmark_network_operation(
                || {
                    let _packet = vec![0u8; 64];
                },
                self.config.latency_iterations,
            )
            .await?;

        // SIMD操作延迟测试
        self.latency_benchmark
            .benchmark_simd_operation(
                || {
                    let _result = 1.0 + 2.0;
                },
                self.config.latency_iterations,
            )
            .await?;

        // 数据库操作延迟测试
        self.latency_benchmark
            .benchmark_database_operation(
                || {
                    let _query = "SELECT * FROM orders";
                },
                self.config.latency_iterations,
            )
            .await?;

        Ok(())
    }

    /// 运行吞吐量测试
    async fn run_throughput_tests(&mut self) -> Result<(), String> {
        // 订单处理吞吐量测试
        self.throughput_benchmark
            .benchmark_order_processing_throughput(
                || {
                    let _order = vec![0u8; 1024];
                },
                self.config.throughput_duration,
                self.config.throughput_batch_size,
            )
            .await?;

        // 内存分配吞吐量测试
        self.throughput_benchmark
            .benchmark_memory_allocation_throughput(
                || {
                    let _data = vec![0u8; 1024];
                },
                self.config.throughput_duration,
                self.config.throughput_batch_size,
            )
            .await?;

        // 网络操作吞吐量测试
        self.throughput_benchmark
            .benchmark_network_throughput(
                || {
                    let _packet = vec![0u8; 64];
                },
                self.config.throughput_duration,
                self.config.throughput_batch_size,
            )
            .await?;

        // SIMD操作吞吐量测试
        self.throughput_benchmark
            .benchmark_simd_throughput(
                || {
                    let _result = 1.0 + 2.0;
                },
                self.config.throughput_duration,
                self.config.throughput_batch_size,
            )
            .await?;

        Ok(())
    }

    /// 运行内存测试
    async fn run_memory_tests(&mut self) -> Result<(), String> {
        // 标准内存分配测试
        self.memory_benchmark
            .benchmark_standard_allocation(self.config.memory_iterations)
            .await?;

        // Bumpalo分配测试
        self.memory_benchmark
            .benchmark_bumpalo_allocation(self.config.memory_iterations)
            .await?;

        // 内存池分配测试
        self.memory_benchmark
            .benchmark_memory_pool_allocation(self.config.memory_iterations)
            .await?;

        // 内存复制测试
        self.memory_benchmark
            .benchmark_memory_copy(self.config.memory_iterations, 1024)
            .await?;

        // 内存移动测试
        self.memory_benchmark
            .benchmark_memory_move(self.config.memory_iterations, 1024)
            .await?;

        Ok(())
    }

    /// 运行网络测试
    async fn run_network_tests(&mut self) -> Result<(), String> {
        // UDP发送测试
        self.network_benchmark
            .benchmark_udp_send(self.config.network_iterations, 64)
            .await?;

        // TCP连接测试
        self.network_benchmark
            .benchmark_tcp_connection(self.config.network_iterations)
            .await?;

        // 网络吞吐量测试
        self.network_benchmark
            .benchmark_network_throughput(Duration::from_secs(10), 64)
            .await?;

        // DPDK性能测试
        self.network_benchmark
            .benchmark_dpdk_performance(self.config.network_iterations, 64)
            .await?;

        Ok(())
    }

    /// 运行SIMD测试
    async fn run_simd_tests(&mut self) -> Result<(), String> {
        // 向量加法测试
        self.simd_benchmark
            .benchmark_vector_addition(self.config.simd_data_size, self.config.simd_iterations)
            .await?;

        // 向量乘法测试
        self.simd_benchmark
            .benchmark_vector_multiplication(
                self.config.simd_data_size,
                self.config.simd_iterations,
            )
            .await?;

        // 向量点积测试
        self.simd_benchmark
            .benchmark_vector_dot_product(self.config.simd_data_size, self.config.simd_iterations)
            .await?;

        // 矩阵乘法测试
        self.simd_benchmark
            .benchmark_matrix_multiplication(32, self.config.simd_iterations)
            .await?;

        // 价格计算测试
        self.simd_benchmark
            .benchmark_price_calculation(self.config.simd_data_size, self.config.simd_iterations)
            .await?;

        Ok(())
    }

    /// 运行订单匹配测试
    async fn run_order_matching_tests(&mut self) -> Result<(), String> {
        // 限价单匹配测试
        self.order_matching_benchmark
            .benchmark_limit_order_matching(self.config.order_matching_count)
            .await?;

        // 市价单匹配测试
        self.order_matching_benchmark
            .benchmark_market_order_matching(self.config.order_matching_count)
            .await?;

        // 批量订单匹配测试
        self.order_matching_benchmark
            .benchmark_batch_order_matching(100, 100)
            .await?;

        // 高并发订单匹配测试
        self.order_matching_benchmark
            .benchmark_concurrent_order_matching(self.config.order_matching_count, 4)
            .await?;

        // 订单簿操作测试
        self.order_matching_benchmark
            .benchmark_orderbook_operations(self.config.order_matching_count)
            .await?;

        Ok(())
    }

    /// 运行压力测试
    async fn run_stress_tests(&mut self) -> Result<(), String> {
        // 高并发订单处理压力测试
        self.stress_test
            .test_high_concurrency_orders(
                self.config.stress_duration,
                self.config.stress_concurrency,
            )
            .await?;

        // 内存压力测试
        self.stress_test
            .test_memory_stress(self.config.stress_duration, 1024)
            .await?;

        // 网络压力测试
        self.stress_test
            .test_network_stress(self.config.stress_duration, 64)
            .await?;

        // 数据库压力测试
        self.stress_test
            .test_database_stress(self.config.stress_duration, 1000)
            .await?;

        // 系统稳定性测试
        self.stress_test
            .test_system_stability(self.config.stress_duration, 0.8)
            .await?;

        Ok(())
    }

    /// 生成完整报告
    pub fn generate_comprehensive_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== Peak Pilot 基准测试综合报告 ===\n\n");

        report.push_str("## 延迟测试报告\n");
        report.push_str(&self.latency_benchmark.generate_report());

        report.push_str("## 吞吐量测试报告\n");
        report.push_str(&self.throughput_benchmark.generate_report());

        report.push_str("## 内存测试报告\n");
        report.push_str(&self.memory_benchmark.generate_report());

        report.push_str("## 网络测试报告\n");
        report.push_str(&self.network_benchmark.generate_report());

        report.push_str("## SIMD测试报告\n");
        report.push_str(&self.simd_benchmark.generate_report());

        report.push_str("## 订单匹配测试报告\n");
        report.push_str(&self.order_matching_benchmark.generate_report());

        report.push_str("## 压力测试报告\n");
        report.push_str(&self.stress_test.generate_report());

        report
    }

    /// 清理所有结果
    pub fn clear_all_results(&mut self) {
        self.latency_benchmark.clear_results();
        self.throughput_benchmark.clear_results();
        self.memory_benchmark.clear_results();
        self.network_benchmark.clear_results();
        self.simd_benchmark.clear_results();
        self.order_matching_benchmark.clear_results();
        self.stress_test.clear_results();
    }
}

impl Default for BenchmarkRunner {
    fn default() -> Self {
        Self::new(BenchmarkConfig::default())
    }
}
