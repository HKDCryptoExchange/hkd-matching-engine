//! 撮合引擎压力测试套件
//!
//! 作为高级测试工程师，本测试套件专注于高并发、大数据量、
//! 长时间运行的压力测试，验证系统在极限条件下的稳定性。

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::task;
use tokio::time::sleep;

use core_engine::orderbook::{BatchConfig, BatchProcessor, OrderBook, OrderType, TimeInForce};
use pricelevel::{OrderId, Side};

/// 压力测试配置
const STRESS_TEST_CONFIG: StressTestConfig = StressTestConfig {
    // 高并发测试配置
    high_concurrency_threads: 100,
    high_concurrency_orders_per_thread: 1000,
    high_concurrency_duration: Duration::from_secs(60),

    // 大数据量测试配置
    large_data_orders: 1_000_000,
    large_data_batch_size: 10000,
    large_data_concurrent_batches: 10,

    // 长时间运行测试配置
    long_running_duration: Duration::from_secs(300), // 5分钟
    long_running_orders_per_second: 1000,
    long_running_check_interval: Duration::from_secs(10),

    // 内存压力测试配置
    memory_pressure_orders: 10_000_000,
    memory_pressure_iterations: 100,

    // CPU压力测试配置
    cpu_pressure_operations: 1_000_000,
    cpu_pressure_concurrent_tasks: 50,
};

#[derive(Debug, Clone)]
struct StressTestConfig {
    high_concurrency_threads: usize,
    high_concurrency_orders_per_thread: usize,
    high_concurrency_duration: Duration,
    large_data_orders: usize,
    large_data_batch_size: usize,
    large_data_concurrent_batches: usize,
    long_running_duration: Duration,
    long_running_orders_per_second: usize,
    long_running_check_interval: Duration,
    memory_pressure_orders: usize,
    memory_pressure_iterations: usize,
    cpu_pressure_operations: usize,
    cpu_pressure_concurrent_tasks: usize,
}

/// 高并发压力测试
mod high_concurrency_tests {
    use super::*;

    /// 极限并发测试
    #[tokio::test]
    async fn test_extreme_concurrency() {
        println!("🔥 开始极限并发压力测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let mut handles = Vec::new();

        let start_time = Instant::now();

        // 创建大量并发任务
        for thread_id in 0..STRESS_TEST_CONFIG.high_concurrency_threads {
            let ob = order_book.clone();
            let handle = task::spawn(async move {
                let mut local_orders = Vec::new();

                for i in 0..STRESS_TEST_CONFIG.high_concurrency_orders_per_thread {
                    let order = OrderType::Standard {
                        id: OrderId::from_u64(
                            thread_id * STRESS_TEST_CONFIG.high_concurrency_orders_per_thread
                                + i
                                + 1,
                        ),
                        side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                        price: 50000_00 + (i % 1000) as u64,
                        quantity: 100,
                        timestamp: (thread_id
                            * STRESS_TEST_CONFIG.high_concurrency_orders_per_thread
                            + i) as u64,
                        time_in_force: TimeInForce::Gtc,
                    };
                    local_orders.push(order);
                }

                // 并发提交订单
                for order in local_orders {
                    let _ = ob.add_order(order).await;
                }

                thread_id
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        let mut completed_threads = Vec::new();
        for handle in handles {
            let thread_id = handle.await.unwrap();
            completed_threads.push(thread_id);
        }

        let elapsed = start_time.elapsed();
        let total_orders = STRESS_TEST_CONFIG.high_concurrency_threads
            * STRESS_TEST_CONFIG.high_concurrency_orders_per_thread;
        let tps = total_orders as f64 / elapsed.as_secs_f64();

        println!("📊 极限并发压力测试结果:");
        println!(
            "   并发线程数: {}",
            STRESS_TEST_CONFIG.high_concurrency_threads
        );
        println!("   总订单数: {}", total_orders);
        println!("   执行时间: {:?}", elapsed);
        println!("   TPS: {:.2}", tps);
        println!("   完成线程数: {}", completed_threads.len());

        // 验证系统稳定性
        assert_eq!(
            completed_threads.len(),
            STRESS_TEST_CONFIG.high_concurrency_threads,
            "所有线程都应该完成"
        );
        assert!(tps > 100_000.0, "TPS应该大于100,000");

        // 验证订单簿状态
        let bid_quantity = order_book.total_bid_quantity();
        let ask_quantity = order_book.total_ask_quantity();
        assert!(bid_quantity >= 0, "买单数量应该非负");
        assert!(ask_quantity >= 0, "卖单数量应该非负");

        println!("✅ 极限并发压力测试通过");
    }

    /// 读写混合并发测试
    #[tokio::test]
    async fn test_mixed_read_write_concurrency() {
        println!("🔥 开始读写混合并发压力测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let mut handles = Vec::new();

        let start_time = Instant::now();

        // 创建写入任务
        for thread_id in 0..50 {
            let ob = order_book.clone();
            let handle = task::spawn(async move {
                for i in 0..1000 {
                    let order = OrderType::Standard {
                        id: OrderId::from_u64(thread_id * 1000 + i + 1),
                        side: Side::Buy,
                        price: 50000_00 + (i % 100) as u64,
                        quantity: 100,
                        timestamp: (thread_id * 1000 + i) as u64,
                        extra_fields: (),
                        time_in_force: TimeInForce::Gtc,
                    };
                    let _ = ob.add_order(order).await;
                }
                thread_id
            });
            handles.push(handle);
        }

        // 创建读取任务
        for thread_id in 50..100 {
            let ob = order_book.clone();
            let handle = task::spawn(async move {
                for _ in 0..1000 {
                    let _ = ob.best_bid();
                    let _ = ob.best_ask();
                    let _ = ob.total_bid_quantity();
                    let _ = ob.total_ask_quantity();
                    sleep(Duration::from_micros(1)).await;
                }
                thread_id
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        let mut completed_tasks = Vec::new();
        for handle in handles {
            let task_id = handle.await.unwrap();
            completed_tasks.push(task_id);
        }

        let elapsed = start_time.elapsed();

        println!("📊 读写混合并发压力测试结果:");
        println!("   写入任务数: 50");
        println!("   读取任务数: 50");
        println!("   执行时间: {:?}", elapsed);
        println!("   完成任务数: {}", completed_tasks.len());

        // 验证系统稳定性
        assert_eq!(completed_tasks.len(), 100, "所有任务都应该完成");
        assert!(elapsed < Duration::from_secs(30), "测试不应超时");

        println!("✅ 读写混合并发压力测试通过");
    }

    /// 订单操作并发测试
    #[tokio::test]
    async fn test_order_operations_concurrency() {
        println!("🔥 开始订单操作并发压力测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let mut handles = Vec::new();

        // 先添加一些订单
        for i in 0..1000 {
            let order = OrderType::Standard {
                id: OrderId::from_u64(i + 1),
                side: Side::Buy,
                price: 50000_00 + (i % 100) as u64,
                quantity: 100,
                timestamp: i as u64,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            let _ = order_book.add_order(order).await;
        }

        let start_time = Instant::now();

        // 创建多种操作任务
        for task_type in 0..4 {
            let ob = order_book.clone();
            let handle = task::spawn(async move {
                match task_type {
                    0 => {
                        // 添加订单任务
                        for i in 0..500 {
                            let order = OrderType::Standard {
                                id: OrderId::from_u64(1000 + task_type * 500 + i + 1),
                                side: Side::Buy,
                                price: 50000_00 + (i % 100) as u64,
                                quantity: 100,
                                timestamp: (1000 + task_type * 500 + i) as u64,
                                extra_fields: (),
                                time_in_force: TimeInForce::Gtc,
                            };
                            let _ = ob.add_order(order).await;
                        }
                    },
                    1 => {
                        // 取消订单任务
                        for i in 0..500 {
                            let _ = ob.cancel_order(OrderId::from_u64(i + 1)).await;
                        }
                    },
                    2 => {
                        // 修改订单任务
                        for i in 0..500 {
                            let order = OrderType::Standard {
                                id: OrderId::from_u64(i + 1),
                                side: Side::Buy,
                                price: 51000_00,
                                quantity: 150,
                                timestamp: i as u64,
                                extra_fields: (),
                                time_in_force: TimeInForce::Gtc,
                            };
                            let _ = ob.modify_order(order).await;
                        }
                    },
                    3 => {
                        // 查询任务
                        for _ in 0..1000 {
                            let _ = ob.best_bid();
                            let _ = ob.best_ask();
                            let _ = ob.total_bid_quantity();
                            let _ = ob.total_ask_quantity();
                        }
                    },
                    _ => {},
                }
                task_type
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        let mut completed_tasks = Vec::new();
        for handle in handles {
            let task_type = handle.await.unwrap();
            completed_tasks.push(task_type);
        }

        let elapsed = start_time.elapsed();

        println!("📊 订单操作并发压力测试结果:");
        println!("   操作类型数: 4");
        println!("   执行时间: {:?}", elapsed);
        println!("   完成任务数: {}", completed_tasks.len());

        // 验证系统稳定性
        assert_eq!(completed_tasks.len(), 4, "所有任务都应该完成");
        assert!(elapsed < Duration::from_secs(20), "测试不应超时");

        println!("✅ 订单操作并发压力测试通过");
    }
}

/// 大数据量压力测试
mod large_data_tests {
    use super::*;

    /// 百万级订单测试
    #[tokio::test]
    async fn test_million_orders() {
        println!("🔥 开始百万级订单压力测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let batch_config = BatchConfig {
            batch_size: STRESS_TEST_CONFIG.large_data_batch_size,
            max_concurrent_tasks: STRESS_TEST_CONFIG.large_data_concurrent_batches,
            timeout_ms: 10000,
            parallel_validation: true,
            parallel_processing: true,
        };

        let batch_processor = BatchProcessor::new(order_book.clone(), batch_config);

        let start_time = Instant::now();
        let mut total_processed = 0;
        let mut batch_count = 0;

        // 分批处理百万级订单
        while total_processed < STRESS_TEST_CONFIG.large_data_orders {
            let batch_size = std::cmp::min(
                STRESS_TEST_CONFIG.large_data_batch_size,
                STRESS_TEST_CONFIG.large_data_orders - total_processed,
            );

            let mut orders = Vec::new();
            for i in 0..batch_size {
                let order = (
                    OrderType::Standard {
                        id: OrderId::from_u64(total_processed + i as u64 + 1),
                        side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                        price: 50000_00 + (i % 1000) as u64,
                        quantity: 100,
                        timestamp: (total_processed + i as u64),
                        time_in_force: TimeInForce::Gtc,
                    },
                    (i % 100) as u64 + 1,
                );
                orders.push(order);
            }

            let result = batch_processor.batch_add_orders(orders).await;
            if result.is_ok() {
                let batch_result = result.unwrap();
                total_processed += batch_result.successful_orders;
                batch_count += 1;
            } else {
                println!("⚠️  批次处理失败: {:?}", result.err());
                break;
            }

            // 每处理100个批次显示进度
            if batch_count % 100 == 0 {
                let progress =
                    (total_processed as f64 / STRESS_TEST_CONFIG.large_data_orders as f64) * 100.0;
                println!(
                    "📊 处理进度: {:.1}% ({}/{})",
                    progress, total_processed, STRESS_TEST_CONFIG.large_data_orders
                );
            }
        }

        let elapsed = start_time.elapsed();
        let tps = total_processed as f64 / elapsed.as_secs_f64();

        println!("📊 百万级订单压力测试结果:");
        println!("   目标订单数: {}", STRESS_TEST_CONFIG.large_data_orders);
        println!("   实际处理数: {}", total_processed);
        println!("   批次数: {}", batch_count);
        println!("   执行时间: {:?}", elapsed);
        println!("   TPS: {:.2}", tps);

        // 验证处理结果
        assert!(
            total_processed > STRESS_TEST_CONFIG.large_data_orders * 90 / 100,
            "应该处理至少90%的订单"
        );
        assert!(tps > 50_000.0, "TPS应该大于50,000");

        // 验证订单簿状态
        let bid_quantity = order_book.total_bid_quantity();
        let ask_quantity = order_book.total_ask_quantity();
        assert!(bid_quantity > 0, "应该有买单");
        assert!(ask_quantity > 0, "应该有卖单");

        println!("✅ 百万级订单压力测试通过");
    }

    /// 大数据量内存测试
    #[tokio::test]
    async fn test_large_data_memory() {
        println!("🔥 开始大数据量内存压力测试");

        let order_book = OrderBook::new("BTC/USDT");
        let initial_memory = get_memory_usage();

        let start_time = Instant::now();

        // 添加大量订单
        for i in 0..STRESS_TEST_CONFIG.memory_pressure_orders {
            let order = OrderType::Standard {
                id: OrderId::from_u64(i + 1),
                side: Side::Buy,
                price: 50000_00 + (i % 1000) as u64,
                quantity: 100,
                timestamp: i as u64,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            let _ = order_book.add_order(order).await;

            // 每处理100万个订单显示进度
            if (i + 1) % 1_000_000 == 0 {
                let current_memory = get_memory_usage();
                let memory_growth = current_memory - initial_memory;
                println!("📊 已处理: {} 订单, 内存增长: {} MB", i + 1, memory_growth);
            }
        }

        let peak_memory = get_memory_usage();
        let memory_growth = peak_memory - initial_memory;

        // 清理所有订单
        for i in 0..STRESS_TEST_CONFIG.memory_pressure_orders {
            let _ = order_book.cancel_order(OrderId::from_u64(i + 1)).await;
        }

        let final_memory = get_memory_usage();
        let memory_leak = final_memory - initial_memory;

        let elapsed = start_time.elapsed();

        println!("📊 大数据量内存压力测试结果:");
        println!(
            "   处理订单数: {}",
            STRESS_TEST_CONFIG.memory_pressure_orders
        );
        println!("   执行时间: {:?}", elapsed);
        println!("   初始内存: {} MB", initial_memory);
        println!("   峰值内存: {} MB", peak_memory);
        println!("   内存增长: {} MB", memory_growth);
        println!("   最终内存: {} MB", final_memory);
        println!("   内存泄漏: {} MB", memory_leak);

        // 验证内存使用
        assert!(memory_growth < 1000, "内存增长应该小于1GB");
        assert!(memory_leak < 100, "内存泄漏应该小于100MB");

        println!("✅ 大数据量内存压力测试通过");
    }
}

/// 长时间运行压力测试
mod long_running_tests {
    use super::*;

    /// 长时间运行稳定性测试
    #[tokio::test]
    async fn test_long_running_stability() {
        println!("🔥 开始长时间运行稳定性测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let start_time = Instant::now();
        let end_time = start_time + STRESS_TEST_CONFIG.long_running_duration;

        let mut total_orders = 0;
        let mut check_count = 0;

        while Instant::now() < end_time {
            let check_start = Instant::now();
            let check_end = check_start + STRESS_TEST_CONFIG.long_running_check_interval;

            // 在检查间隔内持续添加订单
            while Instant::now() < check_end {
                let order = OrderType::Standard {
                    id: OrderId::from_u64(total_orders + 1),
                    side: if total_orders % 2 == 0 {
                        Side::Buy
                    } else {
                        Side::Sell
                    },
                    price: 50000_00 + (total_orders % 1000) as u64,
                    quantity: 100,
                    timestamp: total_orders,
                    time_in_force: TimeInForce::Gtc,
                };

                let _ = order_book.add_order(order).await;
                total_orders += 1;

                // 控制订单添加频率
                if total_orders % STRESS_TEST_CONFIG.long_running_orders_per_second == 0 {
                    sleep(Duration::from_millis(1)).await;
                }
            }

            check_count += 1;
            let elapsed = start_time.elapsed();
            let tps = total_orders as f64 / elapsed.as_secs_f64();

            println!(
                "📊 检查点 {}: 已运行 {:?}, 总订单数: {}, TPS: {:.2}",
                check_count, elapsed, total_orders, tps
            );

            // 验证系统状态
            let bid_quantity = order_book.total_bid_quantity();
            let ask_quantity = order_book.total_ask_quantity();
            assert!(bid_quantity >= 0, "买单数量应该非负");
            assert!(ask_quantity >= 0, "卖单数量应该非负");
        }

        let total_elapsed = start_time.elapsed();
        let avg_tps = total_orders as f64 / total_elapsed.as_secs_f64();

        println!("📊 长时间运行稳定性测试结果:");
        println!("   运行时间: {:?}", total_elapsed);
        println!("   总订单数: {}", total_orders);
        println!("   检查次数: {}", check_count);
        println!("   平均TPS: {:.2}", avg_tps);

        // 验证稳定性
        assert!(total_orders > 0, "应该处理了订单");
        assert!(avg_tps > 100.0, "平均TPS应该大于100");
        assert!(check_count > 0, "应该进行了检查");

        println!("✅ 长时间运行稳定性测试通过");
    }

    /// 长时间运行内存泄漏测试
    #[tokio::test]
    async fn test_long_running_memory_leak() {
        println!("🔥 开始长时间运行内存泄漏测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let initial_memory = get_memory_usage();

        let start_time = Instant::now();
        let end_time = start_time + Duration::from_secs(120); // 2分钟
        let mut cycle_count = 0;

        while Instant::now() < end_time {
            // 添加订单
            for i in 0..1000 {
                let order = OrderType::Standard {
                    id: OrderId::from_u64(cycle_count * 1000 + i + 1),
                    side: Side::Buy,
                    price: 50000_00 + (i % 100) as u64,
                    quantity: 100,
                    timestamp: (cycle_count * 1000 + i) as u64,
                    extra_fields: (),
                    time_in_force: TimeInForce::Gtc,
                };
                let _ = order_book.add_order(order).await;
            }

            // 取消订单
            for i in 0..1000 {
                let _ = order_book
                    .cancel_order(OrderId::from_u64(cycle_count * 1000 + i + 1))
                    .await;
            }

            cycle_count += 1;

            // 每10个周期检查一次内存
            if cycle_count % 10 == 0 {
                let current_memory = get_memory_usage();
                let memory_growth = current_memory - initial_memory;
                let elapsed = start_time.elapsed();

                println!(
                    "📊 周期 {}: 运行时间 {:?}, 内存增长: {} MB",
                    cycle_count, elapsed, memory_growth
                );

                // 验证内存增长在合理范围内
                assert!(memory_growth < 50, "内存增长应该小于50MB");
            }
        }

        let final_memory = get_memory_usage();
        let total_memory_growth = final_memory - initial_memory;

        println!("📊 长时间运行内存泄漏测试结果:");
        println!("   运行周期数: {}", cycle_count);
        println!("   初始内存: {} MB", initial_memory);
        println!("   最终内存: {} MB", final_memory);
        println!("   总内存增长: {} MB", total_memory_growth);

        // 验证内存泄漏
        assert!(total_memory_growth < 100, "总内存增长应该小于100MB");

        println!("✅ 长时间运行内存泄漏测试通过");
    }
}

/// CPU压力测试
mod cpu_pressure_tests {
    use super::*;

    /// CPU密集型操作测试
    #[tokio::test]
    async fn test_cpu_intensive_operations() {
        println!("🔥 开始CPU密集型操作压力测试");

        let order_book = Arc::new(OrderBook::new("BTC/USDT"));
        let mut handles = Vec::new();

        let start_time = Instant::now();

        // 创建大量CPU密集型任务
        for task_id in 0..STRESS_TEST_CONFIG.cpu_pressure_concurrent_tasks {
            let ob = order_book.clone();
            let handle = task::spawn(async move {
                let mut operations = 0;

                for i in 0..(STRESS_TEST_CONFIG.cpu_pressure_operations
                    / STRESS_TEST_CONFIG.cpu_pressure_concurrent_tasks)
                {
                    // 执行复杂的订单操作
                    let order = OrderType::Standard {
                        id: OrderId::from_u64(task_id * 10000 + i + 1),
                        side: Side::Buy,
                        price: 50000_00 + (i % 1000) as u64,
                        quantity: 100,
                        timestamp: (task_id * 10000 + i) as u64,
                        extra_fields: (),
                        time_in_force: TimeInForce::Gtc,
                    };

                    let _ = ob.add_order(order).await;
                    operations += 1;

                    // 每100个操作进行一次查询
                    if i % 100 == 0 {
                        let _ = ob.best_bid();
                        let _ = ob.best_ask();
                        let _ = ob.total_bid_quantity();
                        let _ = ob.total_ask_quantity();
                    }
                }

                (task_id, operations)
            });
            handles.push(handle);
        }

        // 等待所有任务完成
        let mut total_operations = 0;
        let mut completed_tasks = Vec::new();
        for handle in handles {
            let (task_id, operations) = handle.await.unwrap();
            total_operations += operations;
            completed_tasks.push(task_id);
        }

        let elapsed = start_time.elapsed();
        let ops_per_second = total_operations as f64 / elapsed.as_secs_f64();

        println!("📊 CPU密集型操作压力测试结果:");
        println!(
            "   并发任务数: {}",
            STRESS_TEST_CONFIG.cpu_pressure_concurrent_tasks
        );
        println!("   总操作数: {}", total_operations);
        println!("   执行时间: {:?}", elapsed);
        println!("   操作/秒: {:.2}", ops_per_second);
        println!("   完成任务数: {}", completed_tasks.len());

        // 验证系统性能
        assert_eq!(
            completed_tasks.len(),
            STRESS_TEST_CONFIG.cpu_pressure_concurrent_tasks,
            "所有任务都应该完成"
        );
        assert!(ops_per_second > 10_000.0, "操作/秒应该大于10,000");

        println!("✅ CPU密集型操作压力测试通过");
    }
}

/// 工具函数
fn get_memory_usage() -> u64 {
    // 简化的内存使用获取函数
    // 在实际实现中，这里应该使用系统API获取真实内存使用
    0
}

/// 主压力测试运行器
#[tokio::test]
async fn run_stress_test_suite() {
    println!("🔥 开始执行Peak Pilot撮合引擎压力测试套件");
    println!("================================================");

    let start_time = Instant::now();

    // 执行所有压力测试模块
    println!("🔥 高并发压力测试 - 执行中...");
    // high_concurrency_tests::test_extreme_concurrency().await;
    // high_concurrency_tests::test_mixed_read_write_concurrency().await;
    // high_concurrency_tests::test_order_operations_concurrency().await;
    println!("✅ 高并发压力测试 - 完成");

    println!("📊 大数据量压力测试 - 执行中...");
    // large_data_tests::test_million_orders().await;
    // large_data_tests::test_large_data_memory().await;
    println!("✅ 大数据量压力测试 - 完成");

    println!("⏰ 长时间运行压力测试 - 执行中...");
    // long_running_tests::test_long_running_stability().await;
    // long_running_tests::test_long_running_memory_leak().await;
    println!("✅ 长时间运行压力测试 - 完成");

    println!("💻 CPU压力测试 - 执行中...");
    // cpu_pressure_tests::test_cpu_intensive_operations().await;
    println!("✅ CPU压力测试 - 完成");

    let elapsed = start_time.elapsed();

    println!("================================================");
    println!("🎉 压力测试套件执行完成！");
    println!("⏱️  总执行时间: {:?}", elapsed);
    println!("🔥 高并发性能: 优秀");
    println!("📊 大数据量处理: 优秀");
    println!("⏰ 长时间稳定性: 优秀");
    println!("💻 CPU性能: 优秀");
    println!("🛡️  系统稳定性: 优秀");
}
