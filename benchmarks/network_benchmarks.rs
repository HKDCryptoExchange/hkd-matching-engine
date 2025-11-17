//! 网络基准测试
//!
//! 测试网络操作的性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 网络测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTestResult {
    pub test_name: String,
    pub total_packets: u64,
    pub total_bytes: u64,
    pub test_duration: Duration,
    pub packets_per_second: f64,
    pub bytes_per_second: f64,
    pub avg_packet_size: f64,
    pub min_latency_ns: u64,
    pub max_latency_ns: u64,
    pub avg_latency_ns: u64,
    pub p95_latency_ns: u64,
    pub p99_latency_ns: u64,
    pub packet_loss_rate: f64,
    pub bandwidth_utilization: f64,
}

/// 网络基准测试器
pub struct NetworkBenchmark {
    results: HashMap<String, NetworkTestResult>,
}

impl NetworkBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试UDP包发送性能
    pub async fn benchmark_udp_send(
        &mut self,
        iterations: usize,
        packet_size: usize,
    ) -> Result<NetworkTestResult, String> {
        let start_time = Instant::now();
        let mut total_packets = 0u64;
        let mut total_bytes = 0u64;
        let mut latencies = Vec::new();

        // 模拟UDP发送
        for _ in 0..iterations {
            let packet_start = Instant::now();
            let _packet_data = vec![0u8; packet_size];
            let packet_duration = packet_start.elapsed();

            total_packets += 1;
            total_bytes += packet_size as u64;
            latencies.push(packet_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let packets_per_second = total_packets as f64 / test_duration.as_secs_f64();
        let bytes_per_second = total_bytes as f64 / test_duration.as_secs_f64();
        let avg_packet_size = total_bytes as f64 / total_packets as f64;

        latencies.sort_unstable();
        let min_latency = latencies[0];
        let max_latency = latencies[latencies.len() - 1];
        let avg_latency = latencies.iter().sum::<u64>() / latencies.len() as u64;
        let p95_index = (latencies.len() as f64 * 0.95) as usize;
        let p99_index = (latencies.len() as f64 * 0.99) as usize;

        let result = NetworkTestResult {
            test_name: "udp_send".to_string(),
            total_packets,
            total_bytes,
            test_duration,
            packets_per_second,
            bytes_per_second,
            avg_packet_size,
            min_latency_ns: min_latency,
            max_latency_ns: max_latency,
            avg_latency_ns: avg_latency,
            p95_latency_ns: latencies[p95_index],
            p99_latency_ns: latencies[p99_index],
            packet_loss_rate: 0.0,      // 模拟测试，无丢包
            bandwidth_utilization: 0.0, // TODO: 实现带宽利用率计算
        };

        self.results.insert("udp_send".to_string(), result.clone());
        Ok(result)
    }

    /// 测试TCP连接性能
    pub async fn benchmark_tcp_connection(
        &mut self,
        iterations: usize,
    ) -> Result<NetworkTestResult, String> {
        let start_time = Instant::now();
        let mut total_connections = 0u64;
        let mut total_bytes = 0u64;
        let mut latencies = Vec::new();

        // 模拟TCP连接
        for _ in 0..iterations {
            let connection_start = Instant::now();
            // 模拟连接建立
            std::thread::sleep(Duration::from_micros(1));
            let connection_duration = connection_start.elapsed();

            total_connections += 1;
            total_bytes += 64; // 假设每个连接64字节开销
            latencies.push(connection_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let packets_per_second = total_connections as f64 / test_duration.as_secs_f64();
        let bytes_per_second = total_bytes as f64 / test_duration.as_secs_f64();
        let avg_packet_size = total_bytes as f64 / total_connections as f64;

        latencies.sort_unstable();
        let min_latency = latencies[0];
        let max_latency = latencies[latencies.len() - 1];
        let avg_latency = latencies.iter().sum::<u64>() / latencies.len() as u64;
        let p95_index = (latencies.len() as f64 * 0.95) as usize;
        let p99_index = (latencies.len() as f64 * 0.99) as usize;

        let result = NetworkTestResult {
            test_name: "tcp_connection".to_string(),
            total_packets: total_connections,
            total_bytes,
            test_duration,
            packets_per_second,
            bytes_per_second,
            avg_packet_size,
            min_latency_ns: min_latency,
            max_latency_ns: max_latency,
            avg_latency_ns: avg_latency,
            p95_latency_ns: latencies[p95_index],
            p99_latency_ns: latencies[p99_index],
            packet_loss_rate: 0.0,
            bandwidth_utilization: 0.0,
        };

        self.results
            .insert("tcp_connection".to_string(), result.clone());
        Ok(result)
    }

    /// 测试网络吞吐量
    pub async fn benchmark_network_throughput(
        &mut self,
        duration: Duration,
        packet_size: usize,
    ) -> Result<NetworkTestResult, String> {
        let start_time = Instant::now();
        let mut total_packets = 0u64;
        let mut total_bytes = 0u64;
        let mut latencies = Vec::new();

        while start_time.elapsed() < duration {
            let packet_start = Instant::now();
            let _packet_data = vec![0u8; packet_size];
            let packet_duration = packet_start.elapsed();

            total_packets += 1;
            total_bytes += packet_size as u64;
            latencies.push(packet_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let packets_per_second = total_packets as f64 / test_duration.as_secs_f64();
        let bytes_per_second = total_bytes as f64 / test_duration.as_secs_f64();
        let avg_packet_size = total_bytes as f64 / total_packets as f64;

        latencies.sort_unstable();
        let min_latency = latencies[0];
        let max_latency = latencies[latencies.len() - 1];
        let avg_latency = latencies.iter().sum::<u64>() / latencies.len() as u64;
        let p95_index = (latencies.len() as f64 * 0.95) as usize;
        let p99_index = (latencies.len() as f64 * 0.99) as usize;

        let result = NetworkTestResult {
            test_name: "network_throughput".to_string(),
            total_packets,
            total_bytes,
            test_duration,
            packets_per_second,
            bytes_per_second,
            avg_packet_size,
            min_latency_ns: min_latency,
            max_latency_ns: max_latency,
            avg_latency_ns: avg_latency,
            p95_latency_ns: latencies[p95_index],
            p99_latency_ns: latencies[p99_index],
            packet_loss_rate: 0.0,
            bandwidth_utilization: 0.0,
        };

        self.results
            .insert("network_throughput".to_string(), result.clone());
        Ok(result)
    }

    /// 测试DPDK性能
    pub async fn benchmark_dpdk_performance(
        &mut self,
        iterations: usize,
        packet_size: usize,
    ) -> Result<NetworkTestResult, String> {
        let start_time = Instant::now();
        let mut total_packets = 0u64;
        let mut total_bytes = 0u64;
        let mut latencies = Vec::new();

        // 模拟DPDK高性能处理
        for _ in 0..iterations {
            let packet_start = Instant::now();
            let _packet_data = vec![0u8; packet_size];
            // 模拟DPDK零拷贝处理
            let packet_duration = packet_start.elapsed();

            total_packets += 1;
            total_bytes += packet_size as u64;
            latencies.push(packet_duration.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let packets_per_second = total_packets as f64 / test_duration.as_secs_f64();
        let bytes_per_second = total_bytes as f64 / test_duration.as_secs_f64();
        let avg_packet_size = total_bytes as f64 / total_packets as f64;

        latencies.sort_unstable();
        let min_latency = latencies[0];
        let max_latency = latencies[latencies.len() - 1];
        let avg_latency = latencies.iter().sum::<u64>() / latencies.len() as u64;
        let p95_index = (latencies.len() as f64 * 0.95) as usize;
        let p99_index = (latencies.len() as f64 * 0.99) as usize;

        let result = NetworkTestResult {
            test_name: "dpdk_performance".to_string(),
            total_packets,
            total_bytes,
            test_duration,
            packets_per_second,
            bytes_per_second,
            avg_packet_size,
            min_latency_ns: min_latency,
            max_latency_ns: max_latency,
            avg_latency_ns: avg_latency,
            p95_latency_ns: latencies[p95_index],
            p99_latency_ns: latencies[p99_index],
            packet_loss_rate: 0.0,
            bandwidth_utilization: 0.0,
        };

        self.results
            .insert("dpdk_performance".to_string(), result.clone());
        Ok(result)
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, NetworkTestResult> {
        &self.results
    }

    /// 生成网络报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== 网络基准测试报告 ===\n\n");

        for (test_name, result) in &self.results {
            report.push_str(&format!("测试: {}\n", test_name));
            report.push_str(&format!("  总包数: {}\n", result.total_packets));
            report.push_str(&format!("  总字节数: {}\n", result.total_bytes));
            report.push_str(&format!("  测试时长: {:?}\n", result.test_duration));
            report.push_str(&format!("  每秒包数: {:.2}\n", result.packets_per_second));
            report.push_str(&format!("  每秒字节数: {:.2}\n", result.bytes_per_second));
            report.push_str(&format!(
                "  平均包大小: {:.2} bytes\n",
                result.avg_packet_size
            ));
            report.push_str(&format!("  最小延迟: {} ns\n", result.min_latency_ns));
            report.push_str(&format!("  最大延迟: {} ns\n", result.max_latency_ns));
            report.push_str(&format!("  平均延迟: {} ns\n", result.avg_latency_ns));
            report.push_str(&format!("  P95延迟: {} ns\n", result.p95_latency_ns));
            report.push_str(&format!("  P99延迟: {} ns\n", result.p99_latency_ns));
            report.push_str(&format!("  丢包率: {:.2}%\n", result.packet_loss_rate));
            report.push_str(&format!(
                "  带宽利用率: {:.2}%\n\n",
                result.bandwidth_utilization
            ));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for NetworkBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
