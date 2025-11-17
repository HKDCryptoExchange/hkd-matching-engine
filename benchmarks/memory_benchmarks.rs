//! 内存基准测试
//!
//! 测试内存分配、释放和使用的性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 内存测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryTestResult {
    pub test_name: String,
    pub total_allocations: u64,
    pub total_deallocations: u64,
    pub peak_memory_usage: usize,
    pub current_memory_usage: usize,
    pub allocation_time_ns: u64,
    pub deallocation_time_ns: u64,
    pub avg_allocation_time_ns: u64,
    pub avg_deallocation_time_ns: u64,
    pub memory_fragmentation: f64,
    pub test_duration: Duration,
}

/// 内存基准测试器
pub struct MemoryBenchmark {
    results: HashMap<String, MemoryTestResult>,
}

impl MemoryBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试标准内存分配性能
    pub async fn benchmark_standard_allocation(
        &mut self,
        iterations: usize,
    ) -> Result<MemoryTestResult, String> {
        let start_time = Instant::now();
        let mut allocations = Vec::new();
        let mut total_allocation_time = 0u64;
        let mut total_deallocation_time = 0u64;
        let mut peak_memory = 0usize;

        for i in 0..iterations {
            let allocation_start = Instant::now();
            let data = vec![0u8; 1024 * (i % 10 + 1)]; // 1KB to 10KB
            let allocation_time = allocation_start.elapsed().as_nanos() as u64;
            total_allocation_time += allocation_time;

            allocations.push(data);

            let current_memory = allocations.iter().map(|v| v.len()).sum();
            if current_memory > peak_memory {
                peak_memory = current_memory;
            }
        }

        let deallocation_start = Instant::now();
        allocations.clear();
        let deallocation_time = deallocation_start.elapsed().as_nanos() as u64;
        total_deallocation_time += deallocation_time;

        let test_duration = start_time.elapsed();
        let current_memory = 0; // After clear

        let result = MemoryTestResult {
            test_name: "standard_allocation".to_string(),
            total_allocations: iterations as u64,
            total_deallocations: iterations as u64,
            peak_memory_usage: peak_memory,
            current_memory_usage: current_memory,
            allocation_time_ns: total_allocation_time,
            deallocation_time_ns: total_deallocation_time,
            avg_allocation_time_ns: total_allocation_time / iterations as u64,
            avg_deallocation_time_ns: total_deallocation_time / iterations as u64,
            memory_fragmentation: 0.0, // TODO: 实现内存碎片计算
            test_duration,
        };

        self.results
            .insert("standard_allocation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试Bumpalo分配性能
    pub async fn benchmark_bumpalo_allocation(
        &mut self,
        iterations: usize,
    ) -> Result<MemoryTestResult, String> {
        use bumpalo::Bump;

        let start_time = Instant::now();
        let bump = Bump::new();
        let mut total_allocation_time = 0u64;
        let mut peak_memory = 0usize;

        for i in 0..iterations {
            let allocation_start = Instant::now();
            let data = bump.alloc_slice_fill_copy(1024 * (i % 10 + 1), 0u8);
            let allocation_time = allocation_start.elapsed().as_nanos() as u64;
            total_allocation_time += allocation_time;

            let current_memory = data.len();
            if current_memory > peak_memory {
                peak_memory = current_memory;
            }
        }

        let test_duration = start_time.elapsed();
        let current_memory = bump.allocated_bytes();

        let result = MemoryTestResult {
            test_name: "bumpalo_allocation".to_string(),
            total_allocations: iterations as u64,
            total_deallocations: 0, // Bumpalo doesn't support individual deallocation
            peak_memory_usage: peak_memory,
            current_memory_usage: current_memory,
            allocation_time_ns: total_allocation_time,
            deallocation_time_ns: 0,
            avg_allocation_time_ns: total_allocation_time / iterations as u64,
            avg_deallocation_time_ns: 0,
            memory_fragmentation: 0.0,
            test_duration,
        };

        self.results
            .insert("bumpalo_allocation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试内存池分配性能
    pub async fn benchmark_memory_pool_allocation(
        &mut self,
        iterations: usize,
    ) -> Result<MemoryTestResult, String> {
        let start_time = Instant::now();
        let mut total_allocation_time = 0u64;
        let mut total_deallocation_time = 0u64;
        let mut peak_memory = 0usize;
        let mut allocations = Vec::new();

        // 模拟内存池分配
        for _i in 0..iterations {
            let allocation_start = Instant::now();
            let data = vec![0u8; 1024]; // 固定大小
            let allocation_time = allocation_start.elapsed().as_nanos() as u64;
            total_allocation_time += allocation_time;

            allocations.push(data);

            let current_memory = allocations.iter().map(|v| v.len()).sum();
            if current_memory > peak_memory {
                peak_memory = current_memory;
            }
        }

        let deallocation_start = Instant::now();
        allocations.clear();
        let deallocation_time = deallocation_start.elapsed().as_nanos() as u64;
        total_deallocation_time += deallocation_time;

        let test_duration = start_time.elapsed();
        let current_memory = 0;

        let result = MemoryTestResult {
            test_name: "memory_pool_allocation".to_string(),
            total_allocations: iterations as u64,
            total_deallocations: iterations as u64,
            peak_memory_usage: peak_memory,
            current_memory_usage: current_memory,
            allocation_time_ns: total_allocation_time,
            deallocation_time_ns: total_deallocation_time,
            avg_allocation_time_ns: total_allocation_time / iterations as u64,
            avg_deallocation_time_ns: total_deallocation_time / iterations as u64,
            memory_fragmentation: 0.0,
            test_duration,
        };

        self.results
            .insert("memory_pool_allocation".to_string(), result.clone());
        Ok(result)
    }

    /// 测试内存复制性能
    pub async fn benchmark_memory_copy(
        &mut self,
        iterations: usize,
        data_size: usize,
    ) -> Result<MemoryTestResult, String> {
        let start_time = Instant::now();
        let mut total_copy_time = 0u64;
        let source_data = vec![0u8; data_size];

        for _ in 0..iterations {
            let copy_start = Instant::now();
            let _copied_data = source_data.clone();
            let copy_time = copy_start.elapsed().as_nanos() as u64;
            total_copy_time += copy_time;
        }

        let test_duration = start_time.elapsed();

        let result = MemoryTestResult {
            test_name: "memory_copy".to_string(),
            total_allocations: iterations as u64,
            total_deallocations: iterations as u64,
            peak_memory_usage: data_size * 2, // Source + copy
            current_memory_usage: data_size,  // Only source remains
            allocation_time_ns: total_copy_time,
            deallocation_time_ns: 0,
            avg_allocation_time_ns: total_copy_time / iterations as u64,
            avg_deallocation_time_ns: 0,
            memory_fragmentation: 0.0,
            test_duration,
        };

        self.results
            .insert("memory_copy".to_string(), result.clone());
        Ok(result)
    }

    /// 测试内存移动性能
    pub async fn benchmark_memory_move(
        &mut self,
        iterations: usize,
        data_size: usize,
    ) -> Result<MemoryTestResult, String> {
        let start_time = Instant::now();
        let mut total_move_time = 0u64;

        for _ in 0..iterations {
            let move_start = Instant::now();
            let source_data = vec![0u8; data_size];
            let _moved_data = source_data; // Move, not copy
            let move_time = move_start.elapsed().as_nanos() as u64;
            total_move_time += move_time;
        }

        let test_duration = start_time.elapsed();

        let result = MemoryTestResult {
            test_name: "memory_move".to_string(),
            total_allocations: iterations as u64,
            total_deallocations: iterations as u64,
            peak_memory_usage: data_size,
            current_memory_usage: 0,
            allocation_time_ns: total_move_time,
            deallocation_time_ns: 0,
            avg_allocation_time_ns: total_move_time / iterations as u64,
            avg_deallocation_time_ns: 0,
            memory_fragmentation: 0.0,
            test_duration,
        };

        self.results
            .insert("memory_move".to_string(), result.clone());
        Ok(result)
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, MemoryTestResult> {
        &self.results
    }

    /// 生成内存报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== 内存基准测试报告 ===\n\n");

        for (test_name, result) in &self.results {
            report.push_str(&format!("测试: {}\n", test_name));
            report.push_str(&format!("  总分配次数: {}\n", result.total_allocations));
            report.push_str(&format!("  总释放次数: {}\n", result.total_deallocations));
            report.push_str(&format!(
                "  峰值内存使用: {} bytes\n",
                result.peak_memory_usage
            ));
            report.push_str(&format!(
                "  当前内存使用: {} bytes\n",
                result.current_memory_usage
            ));
            report.push_str(&format!("  总分配时间: {} ns\n", result.allocation_time_ns));
            report.push_str(&format!(
                "  总释放时间: {} ns\n",
                result.deallocation_time_ns
            ));
            report.push_str(&format!(
                "  平均分配时间: {} ns\n",
                result.avg_allocation_time_ns
            ));
            report.push_str(&format!(
                "  平均释放时间: {} ns\n",
                result.avg_deallocation_time_ns
            ));
            report.push_str(&format!(
                "  内存碎片率: {:.2}%\n",
                result.memory_fragmentation
            ));
            report.push_str(&format!("  测试时长: {:?}\n\n", result.test_duration));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for MemoryBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
