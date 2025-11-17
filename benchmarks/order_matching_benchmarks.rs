//! 订单匹配基准测试
//!
//! 测试订单匹配引擎的性能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 订单匹配测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderMatchingTestResult {
    pub test_name: String,
    pub total_orders: u64,
    pub matched_orders: u64,
    pub unmatched_orders: u64,
    pub total_trades: u64,
    pub test_duration: Duration,
    pub orders_per_second: f64,
    pub trades_per_second: f64,
    pub match_rate: f64,
    pub avg_match_time_ns: u64,
    pub min_match_time_ns: u64,
    pub max_match_time_ns: u64,
    pub p95_match_time_ns: u64,
    pub p99_match_time_ns: u64,
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f64,
}

/// 订单匹配基准测试器
pub struct OrderMatchingBenchmark {
    results: HashMap<String, OrderMatchingTestResult>,
}

impl OrderMatchingBenchmark {
    pub fn new() -> Self {
        Self {
            results: HashMap::new(),
        }
    }

    /// 测试限价单匹配性能
    pub async fn benchmark_limit_order_matching(
        &mut self,
        order_count: usize,
    ) -> Result<OrderMatchingTestResult, String> {
        let start_time = Instant::now();
        let mut matched_orders = 0u64;
        let mut total_trades = 0u64;
        let mut match_times = Vec::new();

        // 模拟限价单匹配
        for i in 0..order_count {
            let match_start = Instant::now();

            // 模拟订单匹配逻辑
            if i % 2 == 0 {
                matched_orders += 1;
                total_trades += 1;
            }

            let match_time = match_start.elapsed();
            match_times.push(match_time.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let unmatched_orders = order_count as u64 - matched_orders;
        let orders_per_second = order_count as f64 / test_duration.as_secs_f64();
        let trades_per_second = total_trades as f64 / test_duration.as_secs_f64();
        let match_rate = matched_orders as f64 / order_count as f64;

        match_times.sort_unstable();
        let avg_match_time = match_times.iter().sum::<u64>() / match_times.len() as u64;
        let min_match_time = match_times[0];
        let max_match_time = match_times[match_times.len() - 1];
        let p95_index = (match_times.len() as f64 * 0.95) as usize;
        let p99_index = (match_times.len() as f64 * 0.99) as usize;

        let result = OrderMatchingTestResult {
            test_name: "limit_order_matching".to_string(),
            total_orders: order_count as u64,
            matched_orders,
            unmatched_orders,
            total_trades,
            test_duration,
            orders_per_second,
            trades_per_second,
            match_rate,
            avg_match_time_ns: avg_match_time,
            min_match_time_ns: min_match_time,
            max_match_time_ns: max_match_time,
            p95_match_time_ns: match_times[p95_index],
            p99_match_time_ns: match_times[p99_index],
            memory_usage_mb: 0.0,   // TODO: 实现内存使用监控
            cpu_usage_percent: 0.0, // TODO: 实现CPU使用监控
        };

        self.results
            .insert("limit_order_matching".to_string(), result.clone());
        Ok(result)
    }

    /// 测试市价单匹配性能
    pub async fn benchmark_market_order_matching(
        &mut self,
        order_count: usize,
    ) -> Result<OrderMatchingTestResult, String> {
        let start_time = Instant::now();
        let mut matched_orders = 0u64;
        let mut total_trades = 0u64;
        let mut match_times = Vec::new();

        // 模拟市价单匹配（通常匹配率更高）
        for i in 0..order_count {
            let match_start = Instant::now();

            // 模拟市价单匹配逻辑
            if i % 3 != 0 {
                // 更高的匹配率
                matched_orders += 1;
                total_trades += 1;
            }

            let match_time = match_start.elapsed();
            match_times.push(match_time.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let unmatched_orders = order_count as u64 - matched_orders;
        let orders_per_second = order_count as f64 / test_duration.as_secs_f64();
        let trades_per_second = total_trades as f64 / test_duration.as_secs_f64();
        let match_rate = matched_orders as f64 / order_count as f64;

        match_times.sort_unstable();
        let avg_match_time = match_times.iter().sum::<u64>() / match_times.len() as u64;
        let min_match_time = match_times[0];
        let max_match_time = match_times[match_times.len() - 1];
        let p95_index = (match_times.len() as f64 * 0.95) as usize;
        let p99_index = (match_times.len() as f64 * 0.99) as usize;

        let result = OrderMatchingTestResult {
            test_name: "market_order_matching".to_string(),
            total_orders: order_count as u64,
            matched_orders,
            unmatched_orders,
            total_trades,
            test_duration,
            orders_per_second,
            trades_per_second,
            match_rate,
            avg_match_time_ns: avg_match_time,
            min_match_time_ns: min_match_time,
            max_match_time_ns: max_match_time,
            p95_match_time_ns: match_times[p95_index],
            p99_match_time_ns: match_times[p99_index],
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
        };

        self.results
            .insert("market_order_matching".to_string(), result.clone());
        Ok(result)
    }

    /// 测试批量订单匹配性能
    pub async fn benchmark_batch_order_matching(
        &mut self,
        batch_count: usize,
        orders_per_batch: usize,
    ) -> Result<OrderMatchingTestResult, String> {
        let start_time = Instant::now();
        let mut total_orders = 0u64;
        let mut matched_orders = 0u64;
        let mut total_trades = 0u64;
        let mut match_times = Vec::new();

        // 模拟批量订单匹配
        for batch in 0..batch_count {
            let batch_start = Instant::now();

            for i in 0..orders_per_batch {
                total_orders += 1;

                // 模拟批量匹配逻辑
                if (batch + i) % 2 == 0 {
                    matched_orders += 1;
                    total_trades += 1;
                }
            }

            let batch_time = batch_start.elapsed();
            match_times.push(batch_time.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let unmatched_orders = total_orders - matched_orders;
        let orders_per_second = total_orders as f64 / test_duration.as_secs_f64();
        let trades_per_second = total_trades as f64 / test_duration.as_secs_f64();
        let match_rate = matched_orders as f64 / total_orders as f64;

        match_times.sort_unstable();
        let avg_match_time = match_times.iter().sum::<u64>() / match_times.len() as u64;
        let min_match_time = match_times[0];
        let max_match_time = match_times[match_times.len() - 1];
        let p95_index = (match_times.len() as f64 * 0.95) as usize;
        let p99_index = (match_times.len() as f64 * 0.99) as usize;

        let result = OrderMatchingTestResult {
            test_name: "batch_order_matching".to_string(),
            total_orders,
            matched_orders,
            unmatched_orders,
            total_trades,
            test_duration,
            orders_per_second,
            trades_per_second,
            match_rate,
            avg_match_time_ns: avg_match_time,
            min_match_time_ns: min_match_time,
            max_match_time_ns: max_match_time,
            p95_match_time_ns: match_times[p95_index],
            p99_match_time_ns: match_times[p99_index],
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
        };

        self.results
            .insert("batch_order_matching".to_string(), result.clone());
        Ok(result)
    }

    /// 测试高并发订单匹配性能
    pub async fn benchmark_concurrent_order_matching(
        &mut self,
        order_count: usize,
        concurrency: usize,
    ) -> Result<OrderMatchingTestResult, String> {
        let start_time = Instant::now();
        let mut total_orders = 0u64;
        let mut matched_orders = 0u64;
        let mut total_trades = 0u64;
        let mut match_times = Vec::new();

        // 模拟并发订单匹配
        let orders_per_thread = order_count / concurrency;
        let mut handles = Vec::new();

        for thread_id in 0..concurrency {
            let handle = std::thread::spawn(move || {
                let mut local_matched = 0u64;
                let mut local_trades = 0u64;
                let mut local_times = Vec::new();

                for i in 0..orders_per_thread {
                    let match_start = Instant::now();

                    // 模拟并发匹配逻辑
                    if (thread_id + i) % 2 == 0 {
                        local_matched += 1;
                        local_trades += 1;
                    }

                    let match_time = match_start.elapsed();
                    local_times.push(match_time.as_nanos() as u64);
                }

                (local_matched, local_trades, local_times)
            });
            handles.push(handle);
        }

        // 收集结果
        for handle in handles {
            let (local_matched, local_trades, local_times) = handle.join().unwrap();
            matched_orders += local_matched;
            total_trades += local_trades;
            match_times.extend(local_times);
        }

        total_orders = order_count as u64;
        let test_duration = start_time.elapsed();
        let unmatched_orders = total_orders - matched_orders;
        let orders_per_second = total_orders as f64 / test_duration.as_secs_f64();
        let trades_per_second = total_trades as f64 / test_duration.as_secs_f64();
        let match_rate = matched_orders as f64 / total_orders as f64;

        match_times.sort_unstable();
        let avg_match_time = match_times.iter().sum::<u64>() / match_times.len() as u64;
        let min_match_time = match_times[0];
        let max_match_time = match_times[match_times.len() - 1];
        let p95_index = (match_times.len() as f64 * 0.95) as usize;
        let p99_index = (match_times.len() as f64 * 0.99) as usize;

        let result = OrderMatchingTestResult {
            test_name: "concurrent_order_matching".to_string(),
            total_orders,
            matched_orders,
            unmatched_orders,
            total_trades,
            test_duration,
            orders_per_second,
            trades_per_second,
            match_rate,
            avg_match_time_ns: avg_match_time,
            min_match_time_ns: min_match_time,
            max_match_time_ns: max_match_time,
            p95_match_time_ns: match_times[p95_index],
            p99_match_time_ns: match_times[p99_index],
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
        };

        self.results
            .insert("concurrent_order_matching".to_string(), result.clone());
        Ok(result)
    }

    /// 测试订单簿操作性能
    pub async fn benchmark_orderbook_operations(
        &mut self,
        operation_count: usize,
    ) -> Result<OrderMatchingTestResult, String> {
        let start_time = Instant::now();
        let mut total_operations = 0u64;
        let mut successful_operations = 0u64;
        let mut operation_times = Vec::new();

        // 模拟订单簿操作（添加、删除、修改订单）
        for i in 0..operation_count {
            let operation_start = Instant::now();

            // 模拟订单簿操作
            match i % 3 {
                0 => {
                    // 添加订单
                    total_operations += 1;
                    successful_operations += 1;
                },
                1 => {
                    // 删除订单
                    total_operations += 1;
                    successful_operations += 1;
                },
                _ => {
                    // 修改订单
                    total_operations += 1;
                    successful_operations += 1;
                },
            }

            let operation_time = operation_start.elapsed();
            operation_times.push(operation_time.as_nanos() as u64);
        }

        let test_duration = start_time.elapsed();
        let failed_operations = total_operations - successful_operations;
        let operations_per_second = total_operations as f64 / test_duration.as_secs_f64();
        let success_rate = successful_operations as f64 / total_operations as f64;

        operation_times.sort_unstable();
        let avg_operation_time = operation_times.iter().sum::<u64>() / operation_times.len() as u64;
        let min_operation_time = operation_times[0];
        let max_operation_time = operation_times[operation_times.len() - 1];
        let p95_index = (operation_times.len() as f64 * 0.95) as usize;
        let p99_index = (operation_times.len() as f64 * 0.99) as usize;

        let result = OrderMatchingTestResult {
            test_name: "orderbook_operations".to_string(),
            total_orders: total_operations,
            matched_orders: successful_operations,
            unmatched_orders: failed_operations,
            total_trades: 0, // 订单簿操作不产生交易
            test_duration,
            orders_per_second: operations_per_second,
            trades_per_second: 0.0,
            match_rate: success_rate,
            avg_match_time_ns: avg_operation_time,
            min_match_time_ns: min_operation_time,
            max_match_time_ns: max_operation_time,
            p95_match_time_ns: operation_times[p95_index],
            p99_match_time_ns: operation_times[p99_index],
            memory_usage_mb: 0.0,
            cpu_usage_percent: 0.0,
        };

        self.results
            .insert("orderbook_operations".to_string(), result.clone());
        Ok(result)
    }

    /// 获取所有测试结果
    pub fn get_results(&self) -> &HashMap<String, OrderMatchingTestResult> {
        &self.results
    }

    /// 生成订单匹配报告
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("=== 订单匹配基准测试报告 ===\n\n");

        for (test_name, result) in &self.results {
            report.push_str(&format!("测试: {}\n", test_name));
            report.push_str(&format!("  总订单数: {}\n", result.total_orders));
            report.push_str(&format!("  匹配订单数: {}\n", result.matched_orders));
            report.push_str(&format!("  未匹配订单数: {}\n", result.unmatched_orders));
            report.push_str(&format!("  总交易数: {}\n", result.total_trades));
            report.push_str(&format!("  测试时长: {:?}\n", result.test_duration));
            report.push_str(&format!("  每秒订单数: {:.2}\n", result.orders_per_second));
            report.push_str(&format!("  每秒交易数: {:.2}\n", result.trades_per_second));
            report.push_str(&format!("  匹配率: {:.2}%\n", result.match_rate * 100.0));
            report.push_str(&format!(
                "  平均匹配时间: {} ns\n",
                result.avg_match_time_ns
            ));
            report.push_str(&format!(
                "  最小匹配时间: {} ns\n",
                result.min_match_time_ns
            ));
            report.push_str(&format!(
                "  最大匹配时间: {} ns\n",
                result.max_match_time_ns
            ));
            report.push_str(&format!("  P95匹配时间: {} ns\n", result.p95_match_time_ns));
            report.push_str(&format!("  P99匹配时间: {} ns\n", result.p99_match_time_ns));
            report.push_str(&format!("  内存使用: {:.2} MB\n", result.memory_usage_mb));
            report.push_str(&format!(
                "  CPU使用率: {:.2}%\n\n",
                result.cpu_usage_percent
            ));
        }

        report
    }

    /// 清理结果
    pub fn clear_results(&mut self) {
        self.results.clear();
    }
}

impl Default for OrderMatchingBenchmark {
    fn default() -> Self {
        Self::new()
    }
}
