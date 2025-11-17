//! Matching Engine Performance Benchmark
//!
//! Tests the peak performance of the matching engine with various scenarios.
//! Target: 10,000 TPS (Transactions Per Second)

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use matching_engine::{Order, OrderBook, OrderSide, OrderType};
use std::time::Duration;

fn create_market_order(side: OrderSide, size: u64, price: u64) -> Order {
    Order {
        id: format!("order_{}", rand::random::<u64>()),
        user_id: format!("user_{}", rand::random::<u32>() % 1000),
        symbol: "BTC-PERP".to_string(),
        side,
        order_type: OrderType::Limit,
        price,
        size,
        filled: 0,
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64,
        status: matching_engine::OrderStatus::Pending,
    }
}

fn benchmark_single_match(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_match");

    for size in [10, 100, 1000].iter() {
        group.throughput(Throughput::Elements(1));
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut orderbook = OrderBook::new("BTC-PERP".to_string());

                // Add buy order
                let buy_order = create_market_order(OrderSide::Buy, size, 50000);
                orderbook.add_order(black_box(buy_order));

                // Match with sell order
                let sell_order = create_market_order(OrderSide::Sell, size, 50000);
                orderbook.match_order(black_box(sell_order))
            });
        });
    }

    group.finish();
}

fn benchmark_orderbook_depth(c: &mut Criterion) {
    let mut group = c.benchmark_group("orderbook_depth");

    for depth in [10, 100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*depth as u64));
        group.bench_with_input(BenchmarkId::from_parameter(depth), depth, |b, &depth| {
            let mut orderbook = OrderBook::new("BTC-PERP".to_string());

            // Pre-populate orderbook
            for i in 0..depth {
                let buy_price = 50000 - (i as u64 * 10);
                let buy_order = create_market_order(OrderSide::Buy, 10, buy_price);
                orderbook.add_order(buy_order);

                let sell_price = 51000 + (i as u64 * 10);
                let sell_order = create_market_order(OrderSide::Sell, 10, sell_price);
                orderbook.add_order(sell_order);
            }

            b.iter(|| {
                let new_order = create_market_order(OrderSide::Buy, 10, 51000);
                orderbook.match_order(black_box(new_order))
            });
        });
    }

    group.finish();
}

fn benchmark_concurrent_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_matching");
    group.measurement_time(Duration::from_secs(10));

    for concurrency in [1, 10, 100, 1000].iter() {
        group.throughput(Throughput::Elements(*concurrency as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(concurrency),
            concurrency,
            |b, &concurrency| {
                b.iter(|| {
                    let orderbook = std::sync::Arc::new(std::sync::Mutex::new(OrderBook::new(
                        "BTC-PERP".to_string(),
                    )));

                    let handles: Vec<_> = (0..concurrency)
                        .map(|i| {
                            let orderbook = orderbook.clone();
                            std::thread::spawn(move || {
                                let side = if i % 2 == 0 {
                                    OrderSide::Buy
                                } else {
                                    OrderSide::Sell
                                };
                                let price = if i % 2 == 0 { 50000 } else { 50000 };
                                let order = create_market_order(side, 10, price);

                                let mut ob = orderbook.lock().unwrap();
                                ob.match_order(black_box(order))
                            })
                        })
                        .collect();

                    for handle in handles {
                        handle.join().unwrap();
                    }
                });
            },
        );
    }

    group.finish();
}

fn benchmark_market_order_vs_limit_order(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_type_comparison");

    // Market order benchmark
    group.bench_function("market_order", |b| {
        b.iter(|| {
            let mut orderbook = OrderBook::new("BTC-PERP".to_string());

            // Add liquidity
            for i in 0..100 {
                let price = 50000 - (i * 10);
                let order = create_market_order(OrderSide::Buy, 10, price);
                orderbook.add_order(order);
            }

            // Execute market order
            let mut market_order = create_market_order(OrderSide::Sell, 100, 50000);
            market_order.order_type = OrderType::Market;
            orderbook.match_order(black_box(market_order))
        });
    });

    // Limit order benchmark
    group.bench_function("limit_order", |b| {
        b.iter(|| {
            let mut orderbook = OrderBook::new("BTC-PERP".to_string());

            // Add liquidity
            for i in 0..100 {
                let price = 50000 - (i * 10);
                let order = create_market_order(OrderSide::Buy, 10, price);
                orderbook.add_order(order);
            }

            // Execute limit order
            let limit_order = create_market_order(OrderSide::Sell, 10, 49500);
            orderbook.match_order(black_box(limit_order))
        });
    });

    group.finish();
}

fn benchmark_tps_sustained(c: &mut Criterion) {
    let mut group = c.benchmark_group("tps_sustained");
    group.measurement_time(Duration::from_secs(30));
    group.sample_size(10);

    // Target: 10,000 TPS
    group.bench_function("10k_orders_per_second", |b| {
        b.iter(|| {
            let mut orderbook = OrderBook::new("BTC-PERP".to_string());

            // Simulate 1 second of trading at 10K TPS
            for i in 0..10000 {
                let side = if i % 2 == 0 {
                    OrderSide::Buy
                } else {
                    OrderSide::Sell
                };
                let price = 50000 + (i % 100) as u64;
                let order = create_market_order(side, 10, price);
                orderbook.match_order(black_box(order));
            }
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_single_match,
    benchmark_orderbook_depth,
    benchmark_concurrent_matching,
    benchmark_market_order_vs_limit_order,
    benchmark_tps_sustained
);
criterion_main!(benches);
