//! 订单处理性能基准测试

use criterion::{black_box, criterion_group, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

/// 测试订单结构
#[derive(Debug, Clone)]
struct TestOrder {
    id: String,
    symbol: String,
    side: String,
    price: f64,
    quantity: f64,
    timestamp: u64,
}

impl TestOrder {
    fn new(id: String, symbol: &str, side: &str, price: f64, quantity: f64) -> Self {
        Self {
            id,
            symbol: symbol.to_string(),
            side: side.to_string(),
            price,
            quantity,
            timestamp: current_time_millis(),
        }
    }
}

/// 模拟订单处理函数
fn process_order(order: &TestOrder) -> Result<(), String> {
    // 模拟订单验证
    if order.price <= 0.0 || order.quantity <= 0.0 {
        return Err("Invalid order parameters".to_string());
    }

    // 模拟订单处理逻辑
    let _total_value = order.price * order.quantity;

    // 模拟数据库写入
    thread::sleep(std::time::Duration::from_micros(10));

    Ok(())
}

/// 订单处理基准测试
pub fn bench_order_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_processing");

    // 测试不同数量的订单处理
    for order_count in [1, 10, 100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*order_count as u64));

        group.bench_with_input(
            BenchmarkId::new("process_orders", order_count),
            order_count,
            |b, &order_count| {
                // 准备测试数据
                let orders: Vec<TestOrder> = (0..order_count)
                    .map(|i| {
                        TestOrder::new(
                            format!("ORDER_{}", i),
                            "BTCUSDT",
                            if i % 2 == 0 { "BUY" } else { "SELL" },
                            50000.0 + (i as f64 * 0.01),
                            1.0 + (i as f64 * 0.001),
                        )
                    })
                    .collect();

                b.iter(|| {
                    for order in &orders {
                        black_box(process_order(order)).unwrap();
                    }
                });
            },
        );
    }

    group.finish();
}

/// 并发订单处理基准测试
pub fn bench_concurrent_order_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_order_processing");

    for thread_count in [1, 2, 4, 8, 16].iter() {
        group.bench_with_input(
            BenchmarkId::new("concurrent_process", thread_count),
            thread_count,
            |b, &thread_count| {
                b.iter(|| {
                    let orders_per_thread = 1000;
                    let mut handles = Vec::new();

                    for thread_id in 0..thread_count {
                        let handle = thread::spawn(move || {
                            let mut local_processed = 0;

                            for i in 0..orders_per_thread {
                                let order = TestOrder::new(
                                    format!("ORDER_{}_{}", thread_id, i),
                                    "BTCUSDT",
                                    if i % 2 == 0 { "BUY" } else { "SELL" },
                                    50000.0 + (i as f64 * 0.01),
                                    1.0 + (i as f64 * 0.001),
                                );

                                if process_order(&order).is_ok() {
                                    local_processed += 1;
                                }
                            }

                            local_processed
                        });

                        handles.push(handle);
                    }

                    let total_processed: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();

                    black_box(total_processed);
                });
            },
        );
    }

    group.finish();
}

/// 订单验证基准测试
pub fn bench_order_validation(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_validation");

    // 测试不同复杂度的订单验证
    let test_cases = vec![
        ("simple", create_simple_orders(1000)),
        ("complex", create_complex_orders(1000)),
        ("invalid", create_invalid_orders(1000)),
    ];

    for (name, orders) in test_cases {
        group.bench_with_input(
            BenchmarkId::new("validate_orders", name),
            &orders,
            |b, orders| {
                b.iter(|| {
                    for order in orders {
                        black_box(validate_order(order));
                    }
                });
            },
        );
    }

    group.finish();
}

/// 创建简单订单
fn create_simple_orders(count: usize) -> Vec<TestOrder> {
    (0..count)
        .map(|i| TestOrder::new(format!("ORDER_{}", i), "BTCUSDT", "BUY", 50000.0, 1.0))
        .collect()
}

/// 创建复杂订单
fn create_complex_orders(count: usize) -> Vec<TestOrder> {
    (0..count)
        .map(|i| {
            TestOrder::new(
                format!("COMPLEX_ORDER_{}", i),
                &format!("SYMBOL_{}", i % 10),
                if i % 2 == 0 { "BUY" } else { "SELL" },
                50000.0 + (i as f64 * 0.01),
                1.0 + (i as f64 * 0.001),
            )
        })
        .collect()
}

/// 创建无效订单
fn create_invalid_orders(count: usize) -> Vec<TestOrder> {
    (0..count)
        .map(|i| {
            TestOrder::new(
                format!("INVALID_ORDER_{}", i),
                "BTCUSDT",
                "BUY",
                if i % 2 == 0 { -1.0 } else { 0.0 }, // 无效价格
                1.0,
            )
        })
        .collect()
}

/// 订单验证函数
fn validate_order(order: &TestOrder) -> bool {
    // 基本验证
    if order.price <= 0.0 || order.quantity <= 0.0 {
        return false;
    }

    // 符号验证
    if order.symbol.is_empty() {
        return false;
    }

    // 方向验证
    if order.side != "BUY" && order.side != "SELL" {
        return false;
    }

    // 价格范围验证
    if order.price > 1_000_000.0 || order.price < 0.000001 {
        return false;
    }

    // 数量范围验证
    if order.quantity > 1_000_000.0 || order.quantity < 0.000001 {
        return false;
    }

    true
}

/// 辅助函数
fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

criterion_group!(
    order_processing_benches,
    bench_order_processing,
    bench_concurrent_order_processing,
    bench_order_validation
);
