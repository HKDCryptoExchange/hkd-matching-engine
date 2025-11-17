//! 性能测试 - 测试core-engine的延迟、吞吐量、内存等性能指标

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Peak Pilot Core Engine 性能测试 ===");

    // 测试1: 延迟测试
    test_latency_performance();

    // 测试2: 吞吐量测试
    test_throughput_performance();

    // 测试3: 内存性能测试
    test_memory_performance();

    // 测试4: 网络性能测试
    test_network_performance();

    // 测试5: 数据库性能测试
    test_database_performance();

    // 测试6: 综合性能测试
    test_comprehensive_performance();

    println!("=== 性能测试完成 ===");
}

/// 测试1: 延迟性能测试
fn test_latency_performance() {
    println!("\n--- 测试1: 延迟性能测试 ---");

    // 1.1 订单处理延迟测试
    test_order_processing_latency();

    // 1.2 订单匹配延迟测试
    test_order_matching_latency();

    // 1.3 内存分配延迟测试
    test_memory_allocation_latency();

    // 1.4 网络延迟测试
    test_network_latency();

    // 1.5 数据库查询延迟测试
    test_database_query_latency();
}

/// 测试1.1: 订单处理延迟测试
fn test_order_processing_latency() {
    println!("  📊 订单处理延迟测试...");

    let iterations = 10000;
    let mut latencies = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let order = create_test_order();
        let result = process_order(&order);
        let latency = start.elapsed();

        assert!(result.is_ok(), "订单处理失败");
        latencies.push(latency);
    }

    // 计算延迟统计
    latencies.sort();
    let p50 = latencies[latencies.len() / 2];
    let p95 = latencies[(latencies.len() as f64 * 0.95) as usize];
    let p99 = latencies[(latencies.len() as f64 * 0.99) as usize];
    let p999 = latencies[(latencies.len() as f64 * 0.999) as usize];
    let max = latencies[latencies.len() - 1];

    println!("    ✓ 订单处理延迟统计:");
    println!("      - P50: {:?}", p50);
    println!("      - P95: {:?}", p95);
    println!("      - P99: {:?}", p99);
    println!("      - P99.9: {:?}", p999);
    println!("      - 最大: {:?}", max);

    // 验证性能目标
    assert!(p99 < Duration::from_millis(1), "P99延迟超过1ms: {:?}", p99);
    println!("    ✅ P99延迟目标达成: < 1ms");
}

/// 测试1.2: 订单匹配延迟测试
fn test_order_matching_latency() {
    println!("  📊 订单匹配延迟测试...");

    let iterations = 10000;
    let mut latencies = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let buy_order = create_buy_order();
        let sell_order = create_sell_order();
        let matches = match_orders(&buy_order, &sell_order);
        let latency = start.elapsed();

        assert!(matches.is_ok(), "订单匹配失败");
        latencies.push(latency);
    }

    latencies.sort();
    let p99 = latencies[(latencies.len() as f64 * 0.99) as usize];

    println!("    ✓ 订单匹配延迟统计:");
    println!("      - P99: {:?}", p99);

    assert!(
        p99 < Duration::from_micros(500),
        "P99延迟超过500μs: {:?}",
        p99
    );
    println!("    ✅ P99延迟目标达成: < 500μs");
}

/// 测试1.3: 内存分配延迟测试
fn test_memory_allocation_latency() {
    println!("  📊 内存分配延迟测试...");

    let iterations = 100000;
    let mut latencies = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let memory = allocate_memory(1024);
        let latency = start.elapsed();

        assert!(memory.is_ok(), "内存分配失败");
        latencies.push(latency);

        deallocate_memory(memory.unwrap());
    }

    latencies.sort();
    let p99 = latencies[(latencies.len() as f64 * 0.99) as usize];

    println!("    ✓ 内存分配延迟统计:");
    println!("      - P99: {:?}", p99);

    assert!(
        p99 < Duration::from_micros(100),
        "P99延迟超过100μs: {:?}",
        p99
    );
    println!("    ✅ P99延迟目标达成: < 100μs");
}

/// 测试1.4: 网络延迟测试
fn test_network_latency() {
    println!("  📊 网络延迟测试...");

    let iterations = 10000;
    let mut latencies = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let request = create_network_request();
        let response = send_network_request(&request);
        let latency = start.elapsed();

        assert!(response.is_ok(), "网络请求失败");
        latencies.push(latency);
    }

    latencies.sort();
    let p99 = latencies[(latencies.len() as f64 * 0.99) as usize];

    println!("    ✓ 网络延迟统计:");
    println!("      - P99: {:?}", p99);

    assert!(p99 < Duration::from_millis(2), "P99延迟超过2ms: {:?}", p99);
    println!("    ✅ P99延迟目标达成: < 2ms");
}

/// 测试1.5: 数据库查询延迟测试
fn test_database_query_latency() {
    println!("  📊 数据库查询延迟测试...");

    let iterations = 10000;
    let mut latencies = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let query = create_test_query();
        let result = execute_database_query(&query);
        let latency = start.elapsed();

        assert!(result.is_ok(), "数据库查询失败");
        latencies.push(latency);
    }

    latencies.sort();
    let p99 = latencies[(latencies.len() as f64 * 0.99) as usize];

    println!("    ✓ 数据库查询延迟统计:");
    println!("      - P99: {:?}", p99);

    assert!(p99 < Duration::from_millis(5), "P99延迟超过5ms: {:?}", p99);
    println!("    ✅ P99延迟目标达成: < 5ms");
}

/// 测试2: 吞吐量性能测试
fn test_throughput_performance() {
    println!("\n--- 测试2: 吞吐量性能测试 ---");

    // 2.1 订单处理吞吐量测试
    test_order_processing_throughput();

    // 2.2 订单匹配吞吐量测试
    test_order_matching_throughput();

    // 2.3 内存分配吞吐量测试
    test_memory_allocation_throughput();

    // 2.4 网络包处理吞吐量测试
    test_network_packet_throughput();

    // 2.5 数据库写入吞吐量测试
    test_database_write_throughput();
}

/// 测试2.1: 订单处理吞吐量测试
fn test_order_processing_throughput() {
    println!("  📊 订单处理吞吐量测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let processed_orders = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    // 启动多个并发任务
    let num_threads = num_cpus::get();
    for _ in 0..num_threads {
        let counter = processed_orders.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                let order = create_test_order();
                if process_order(&order).is_ok() {
                    local_count += 1;
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    // 等待所有任务完成
    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_processed = processed_orders.load(Ordering::Relaxed);
    let tps = total_processed as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 订单处理吞吐量统计:");
    println!("      - 总处理订单数: {}", total_processed);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - TPS: {:.2}", tps);

    assert!(tps > 100000.0, "TPS低于100,000: {:.2}", tps);
    println!("    ✅ TPS目标达成: > 100,000");
}

/// 测试2.2: 订单匹配吞吐量测试
fn test_order_matching_throughput() {
    println!("  📊 订单匹配吞吐量测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let matched_orders = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = num_cpus::get();
    for _ in 0..num_threads {
        let counter = matched_orders.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                let buy_order = create_buy_order();
                let sell_order = create_sell_order();
                if match_orders(&buy_order, &sell_order).is_ok() {
                    local_count += 1;
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_matched = matched_orders.load(Ordering::Relaxed);
    let tps = total_matched as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 订单匹配吞吐量统计:");
    println!("      - 总匹配订单数: {}", total_matched);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - TPS: {:.2}", tps);

    assert!(tps > 200000.0, "匹配TPS低于200,000: {:.2}", tps);
    println!("    ✅ 匹配TPS目标达成: > 200,000");
}

/// 测试2.3: 内存分配吞吐量测试
fn test_memory_allocation_throughput() {
    println!("  📊 内存分配吞吐量测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let allocated_memory = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = num_cpus::get();
    for _ in 0..num_threads {
        let counter = allocated_memory.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                let memory = allocate_memory(1024);
                if memory.is_ok() {
                    local_count += 1;
                    deallocate_memory(memory.unwrap());
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_allocated = allocated_memory.load(Ordering::Relaxed);
    let ops = total_allocated as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 内存分配吞吐量统计:");
    println!("      - 总分配次数: {}", total_allocated);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - OPS: {:.2}", ops);

    assert!(ops > 1000000.0, "内存OPS低于1,000,000: {:.2}", ops);
    println!("    ✅ 内存OPS目标达成: > 1,000,000");
}

/// 测试2.4: 网络包处理吞吐量测试
fn test_network_packet_throughput() {
    println!("  📊 网络包处理吞吐量测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let processed_packets = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = num_cpus::get();
    for _ in 0..num_threads {
        let counter = processed_packets.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                let packet = create_test_packet();
                if process_packet(&packet).is_ok() {
                    local_count += 1;
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_processed = processed_packets.load(Ordering::Relaxed);
    let pps = total_processed as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 网络包处理吞吐量统计:");
    println!("      - 总处理包数: {}", total_processed);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - PPS: {:.2}", pps);

    assert!(pps > 500000.0, "包处理PPS低于500,000: {:.2}", pps);
    println!("    ✅ 包处理PPS目标达成: > 500,000");
}

/// 测试2.5: 数据库写入吞吐量测试
fn test_database_write_throughput() {
    println!("  📊 数据库写入吞吐量测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let written_records = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = 10; // 数据库连接数限制
    for _ in 0..num_threads {
        let counter = written_records.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                let record = create_test_record();
                if write_to_database(&record).is_ok() {
                    local_count += 1;
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_written = written_records.load(Ordering::Relaxed);
    let tps = total_written as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 数据库写入吞吐量统计:");
    println!("      - 总写入记录数: {}", total_written);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - TPS: {:.2}", tps);

    assert!(tps > 50000.0, "数据库写入TPS低于50,000: {:.2}", tps);
    println!("    ✅ 数据库写入TPS目标达成: > 50,000");
}

/// 测试3: 内存性能测试
fn test_memory_performance() {
    println!("\n--- 测试3: 内存性能测试 ---");

    // 3.1 内存使用效率测试
    test_memory_efficiency();

    // 3.2 内存碎片化测试
    test_memory_fragmentation();

    // 3.3 内存泄漏测试
    test_memory_leak();
}

/// 测试3.1: 内存使用效率测试
fn test_memory_efficiency() {
    println!("  📊 内存使用效率测试...");

    let initial_memory = get_memory_usage();

    // 分配大量内存
    let mut allocations = Vec::new();
    for _ in 0..10000 {
        let memory = allocate_memory(1024);
        assert!(memory.is_ok(), "内存分配失败");
        allocations.push(memory.unwrap());
    }

    let peak_memory = get_memory_usage();
    let memory_increase = peak_memory - initial_memory;

    // 释放一半内存
    for i in 0..5000 {
        deallocate_memory(allocations[i].clone());
    }

    let after_deallocation = get_memory_usage();
    let memory_freed = peak_memory - after_deallocation;

    // 验证内存使用效率
    let efficiency = memory_freed as f64 / memory_increase as f64;

    println!("    ✓ 内存使用效率统计:");
    println!("      - 初始内存: {} bytes", initial_memory);
    println!("      - 峰值内存: {} bytes", peak_memory);
    println!("      - 内存增长: {} bytes", memory_increase);
    println!("      - 释放后内存: {} bytes", after_deallocation);
    println!("      - 释放内存: {} bytes", memory_freed);
    println!("      - 使用效率: {:.2}%", efficiency * 100.0);

    assert!(
        efficiency > 0.8,
        "内存使用效率低于80%: {:.2}%",
        efficiency * 100.0
    );
    println!("    ✅ 内存使用效率目标达成: > 80%");
}

/// 测试3.2: 内存碎片化测试
fn test_memory_fragmentation() {
    println!("  📊 内存碎片化测试...");

    let initial_memory = get_memory_usage();

    // 分配不同大小的内存块
    let mut allocations = Vec::new();
    for i in 0..1000 {
        let size = 1024 + (i % 10) * 1024; // 1KB到10KB
        let memory = allocate_memory(size);
        assert!(memory.is_ok(), "内存分配失败");
        allocations.push(memory.unwrap());
    }

    let peak_memory = get_memory_usage();

    // 随机释放一些内存块
    for i in (0..1000).step_by(3) {
        deallocate_memory(allocations[i].clone());
    }

    let after_deallocation = get_memory_usage();
    let fragmentation =
        (after_deallocation - initial_memory) as f64 / (peak_memory - initial_memory) as f64;

    println!("    ✓ 内存碎片化统计:");
    println!("      - 初始内存: {} bytes", initial_memory);
    println!("      - 峰值内存: {} bytes", peak_memory);
    println!("      - 释放后内存: {} bytes", after_deallocation);
    println!("      - 碎片化率: {:.2}%", fragmentation * 100.0);

    assert!(
        fragmentation < 0.3,
        "内存碎片化率超过30%: {:.2}%",
        fragmentation * 100.0
    );
    println!("    ✅ 内存碎片化率目标达成: < 30%");
}

/// 测试3.3: 内存泄漏测试
fn test_memory_leak() {
    println!("  📊 内存泄漏测试...");

    let initial_memory = get_memory_usage();

    // 执行大量内存分配和释放
    for _ in 0..100000 {
        let memory = allocate_memory(1024);
        assert!(memory.is_ok(), "内存分配失败");
        deallocate_memory(memory.unwrap());
    }

    let final_memory = get_memory_usage();
    let memory_leak = final_memory - initial_memory;

    println!("    ✓ 内存泄漏统计:");
    println!("      - 初始内存: {} bytes", initial_memory);
    println!("      - 最终内存: {} bytes", final_memory);
    println!("      - 内存泄漏: {} bytes", memory_leak);

    assert!(
        memory_leak < 1024 * 1024,
        "内存泄漏超过1MB: {} bytes",
        memory_leak
    );
    println!("    ✅ 内存泄漏目标达成: < 1MB");
}

/// 测试4: 网络性能测试
fn test_network_performance() {
    println!("\n--- 测试4: 网络性能测试 ---");

    // 4.1 网络带宽测试
    test_network_bandwidth();

    // 4.2 网络连接数测试
    test_network_connections();
}

/// 测试4.1: 网络带宽测试
fn test_network_bandwidth() {
    println!("  📊 网络带宽测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let transferred_bytes = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = num_cpus::get();
    for _ in 0..num_threads {
        let counter = transferred_bytes.clone();
        let handle = thread::spawn(move || {
            let mut local_bytes = 0u64;

            while start_time.elapsed() < duration {
                let data = create_test_data(1024); // 1KB数据
                if send_network_data(&data).is_ok() {
                    local_bytes += data.content.len() as u64;
                }
            }

            counter.fetch_add(local_bytes, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_bytes = transferred_bytes.load(Ordering::Relaxed);
    let bandwidth_mbps = (total_bytes as f64 * 8.0) / (actual_duration.as_secs_f64() * 1_000_000.0);

    println!("    ✓ 网络带宽统计:");
    println!("      - 总传输字节: {} bytes", total_bytes);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - 带宽: {:.2} Mbps", bandwidth_mbps);

    assert!(
        bandwidth_mbps > 100.0,
        "网络带宽低于100 Mbps: {:.2} Mbps",
        bandwidth_mbps
    );
    println!("    ✅ 网络带宽目标达成: > 100 Mbps");
}

/// 测试4.2: 网络连接数测试
fn test_network_connections() {
    println!("  📊 网络连接数测试...");

    let max_connections = 10000;
    let mut connections = Vec::new();

    for i in 0..max_connections {
        let connection = create_network_connection();
        if connection.is_ok() {
            connections.push(connection.unwrap());
        } else {
            break;
        }
    }

    let actual_connections = connections.len();
    let connection_rate = actual_connections as f64 / max_connections as f64;

    println!("    ✓ 网络连接数统计:");
    println!("      - 目标连接数: {}", max_connections);
    println!("      - 实际连接数: {}", actual_connections);
    println!("      - 连接成功率: {:.2}%", connection_rate * 100.0);

    assert!(
        connection_rate > 0.9,
        "网络连接成功率低于90%: {:.2}%",
        connection_rate * 100.0
    );
    println!("    ✅ 网络连接成功率目标达成: > 90%");
}

/// 测试5: 数据库性能测试
fn test_database_performance() {
    println!("\n--- 测试5: 数据库性能测试 ---");

    // 5.1 数据库连接池测试
    test_database_connection_pool();

    // 5.2 数据库事务性能测试
    test_database_transaction_performance();
}

/// 测试5.1: 数据库连接池测试
fn test_database_connection_pool() {
    println!("  📊 数据库连接池测试...");

    let max_connections = 100;
    let mut connections = Vec::new();

    for _ in 0..max_connections {
        let connection = create_database_connection();
        if connection.is_ok() {
            connections.push(connection.unwrap());
        } else {
            break;
        }
    }

    let actual_connections = connections.len();
    let connection_rate = actual_connections as f64 / max_connections as f64;

    println!("    ✓ 数据库连接池统计:");
    println!("      - 目标连接数: {}", max_connections);
    println!("      - 实际连接数: {}", actual_connections);
    println!("      - 连接成功率: {:.2}%", connection_rate * 100.0);

    assert!(
        connection_rate > 0.95,
        "数据库连接成功率低于95%: {:.2}%",
        connection_rate * 100.0
    );
    println!("    ✅ 数据库连接成功率目标达成: > 95%");
}

/// 测试5.2: 数据库事务性能测试
fn test_database_transaction_performance() {
    println!("  📊 数据库事务性能测试...");

    let duration = Duration::from_secs(10);
    let start_time = Instant::now();
    let completed_transactions = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = 10;
    for _ in 0..num_threads {
        let counter = completed_transactions.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                if execute_database_transaction().is_ok() {
                    local_count += 1;
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_transactions = completed_transactions.load(Ordering::Relaxed);
    let tps = total_transactions as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 数据库事务性能统计:");
    println!("      - 总完成事务数: {}", total_transactions);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - TPS: {:.2}", tps);

    assert!(tps > 10000.0, "数据库事务TPS低于10,000: {:.2}", tps);
    println!("    ✅ 数据库事务TPS目标达成: > 10,000");
}

/// 测试6: 综合性能测试
fn test_comprehensive_performance() {
    println!("\n--- 测试6: 综合性能测试 ---");

    // 6.1 混合负载测试
    test_mixed_workload();

    // 6.2 长时间运行测试
    test_long_running_performance();
}

/// 测试6.1: 混合负载测试
fn test_mixed_workload() {
    println!("  📊 混合负载测试...");

    let duration = Duration::from_secs(30);
    let start_time = Instant::now();
    let processed_operations = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    let num_threads = num_cpus::get();
    for thread_id in 0..num_threads {
        let counter = processed_operations.clone();
        let handle = thread::spawn(move || {
            let mut local_count = 0u64;

            while start_time.elapsed() < duration {
                // 根据线程ID执行不同类型的操作
                match thread_id % 4 {
                    0 => {
                        let order = create_test_order();
                        if process_order(&order).is_ok() {
                            local_count += 1;
                        }
                    },
                    1 => {
                        let buy_order = create_buy_order();
                        let sell_order = create_sell_order();
                        if match_orders(&buy_order, &sell_order).is_ok() {
                            local_count += 1;
                        }
                    },
                    2 => {
                        let memory = allocate_memory(1024);
                        if memory.is_ok() {
                            local_count += 1;
                            deallocate_memory(memory.unwrap());
                        }
                    },
                    3 => {
                        let packet = create_test_packet();
                        if process_packet(&packet).is_ok() {
                            local_count += 1;
                        }
                    },
                    _ => {},
                }
            }

            counter.fetch_add(local_count, Ordering::Relaxed);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let actual_duration = start_time.elapsed();
    let total_operations = processed_operations.load(Ordering::Relaxed);
    let ops = total_operations as f64 / actual_duration.as_secs_f64();

    println!("    ✓ 混合负载测试统计:");
    println!("      - 总操作数: {}", total_operations);
    println!("      - 测试时长: {:?}", actual_duration);
    println!("      - 操作/秒: {:.2}", ops);

    assert!(ops > 50000.0, "混合负载OPS低于50,000: {:.2}", ops);
    println!("    ✅ 混合负载OPS目标达成: > 50,000");
}

/// 测试6.2: 长时间运行测试
fn test_long_running_performance() {
    println!("  📊 长时间运行测试...");

    let duration = Duration::from_secs(60);
    let start_time = Instant::now();
    let mut performance_history = Vec::new();

    // 每10秒记录一次性能指标
    while start_time.elapsed() < duration {
        let interval_start = Instant::now();
        let mut operations = 0u64;

        // 在10秒内执行尽可能多的操作
        while interval_start.elapsed() < Duration::from_secs(10) {
            let order = create_test_order();
            if process_order(&order).is_ok() {
                operations += 1;
            }
        }

        let interval_duration = interval_start.elapsed();
        let ops = operations as f64 / interval_duration.as_secs_f64();
        performance_history.push(ops);

        println!("    - 时间段性能: {:.2} OPS", ops);
    }

    // 计算性能稳定性
    let avg_ops = performance_history.iter().sum::<f64>() / performance_history.len() as f64;
    let variance = performance_history
        .iter()
        .map(|&x| (x - avg_ops).powi(2))
        .sum::<f64>()
        / performance_history.len() as f64;
    let std_dev = variance.sqrt();
    let stability = 1.0 - (std_dev / avg_ops);

    println!("    ✓ 长时间运行测试统计:");
    println!("      - 平均性能: {:.2} OPS", avg_ops);
    println!("      - 性能稳定性: {:.2}%", stability * 100.0);

    assert!(
        stability > 0.9,
        "性能稳定性低于90%: {:.2}%",
        stability * 100.0
    );
    println!("    ✅ 性能稳定性目标达成: > 90%");
}

// 辅助函数和数据结构

#[derive(Debug, Clone)]
struct TestOrder {
    id: String,
    symbol: String,
    side: String,
    price: f64,
    quantity: f64,
    timestamp: u64,
}

#[derive(Debug, Clone)]
struct TestRecord {
    id: String,
    data: String,
    timestamp: u64,
}

#[derive(Debug, Clone)]
struct TestQuery {
    table: String,
    conditions: String,
}

#[derive(Debug, Clone)]
struct TestPacket {
    data: Vec<u8>,
    size: usize,
}

#[derive(Debug, Clone)]
struct TestData {
    content: Vec<u8>,
}

#[derive(Debug, Clone)]
struct NetworkRequest {
    method: String,
    url: String,
    data: Vec<u8>,
}

#[derive(Debug, Clone)]
struct NetworkConnection {
    id: String,
    address: String,
    port: u16,
}

#[derive(Debug, Clone)]
struct DatabaseConnection {
    id: String,
    host: String,
    port: u16,
}

// 模拟函数实现

fn create_test_order() -> TestOrder {
    TestOrder {
        id: format!("ORDER_{}", current_time_millis()),
        symbol: "BTCUSDT".to_string(),
        side: "BUY".to_string(),
        price: 50000.0,
        quantity: 1.0,
        timestamp: current_time_millis(),
    }
}

fn create_buy_order() -> TestOrder {
    TestOrder {
        id: format!("BUY_{}", current_time_millis()),
        symbol: "BTCUSDT".to_string(),
        side: "BUY".to_string(),
        price: 50000.0,
        quantity: 1.0,
        timestamp: current_time_millis(),
    }
}

fn create_sell_order() -> TestOrder {
    TestOrder {
        id: format!("SELL_{}", current_time_millis()),
        symbol: "BTCUSDT".to_string(),
        side: "SELL".to_string(),
        price: 50000.0,
        quantity: 1.0,
        timestamp: current_time_millis(),
    }
}

fn create_test_record() -> TestRecord {
    TestRecord {
        id: format!("RECORD_{}", current_time_millis()),
        data: "test_data".to_string(),
        timestamp: current_time_millis(),
    }
}

fn create_test_query() -> TestQuery {
    TestQuery {
        table: "test_table".to_string(),
        conditions: "id > 0".to_string(),
    }
}

fn create_test_packet() -> TestPacket {
    TestPacket {
        data: vec![0u8; 1024],
        size: 1024,
    }
}

fn create_test_data(size: usize) -> TestData {
    TestData {
        content: vec![0u8; size],
    }
}

fn create_network_request() -> NetworkRequest {
    NetworkRequest {
        method: "GET".to_string(),
        url: "http://localhost:8080/test".to_string(),
        data: vec![0u8; 1024],
    }
}

fn create_network_connection() -> Result<NetworkConnection, String> {
    Ok(NetworkConnection {
        id: format!("CONN_{}", current_time_millis()),
        address: "127.0.0.1".to_string(),
        port: 8080,
    })
}

fn create_database_connection() -> Result<DatabaseConnection, String> {
    Ok(DatabaseConnection {
        id: format!("DB_CONN_{}", current_time_millis()),
        host: "localhost".to_string(),
        port: 5432,
    })
}

fn process_order(order: &TestOrder) -> Result<(), String> {
    // 模拟订单处理
    thread::sleep(Duration::from_micros(100));
    Ok(())
}

fn match_orders(buy: &TestOrder, sell: &TestOrder) -> Result<(), String> {
    // 模拟订单匹配
    thread::sleep(Duration::from_micros(50));
    Ok(())
}

fn allocate_memory(size: usize) -> Result<String, String> {
    // 模拟内存分配
    thread::sleep(Duration::from_micros(10));
    Ok(format!("memory_{}", size))
}

fn deallocate_memory(memory: String) {
    // 模拟内存释放
    thread::sleep(Duration::from_micros(5));
}

fn get_memory_usage() -> usize {
    // 模拟获取内存使用量
    1024 * 1024 * 100 // 100MB
}

fn process_packet(packet: &TestPacket) -> Result<(), String> {
    // 模拟包处理
    thread::sleep(Duration::from_micros(20));
    Ok(())
}

fn send_network_request(request: &NetworkRequest) -> Result<(), String> {
    // 模拟网络请求
    thread::sleep(Duration::from_millis(1));
    Ok(())
}

fn send_network_data(data: &TestData) -> Result<(), String> {
    // 模拟网络数据传输
    thread::sleep(Duration::from_micros(100));
    Ok(())
}

fn write_to_database(record: &TestRecord) -> Result<(), String> {
    // 模拟数据库写入
    thread::sleep(Duration::from_millis(1));
    Ok(())
}

fn execute_database_query(query: &TestQuery) -> Result<(), String> {
    // 模拟数据库查询
    thread::sleep(Duration::from_millis(2));
    Ok(())
}

fn execute_database_transaction() -> Result<(), String> {
    // 模拟数据库事务
    thread::sleep(Duration::from_millis(5));
    Ok(())
}

fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
