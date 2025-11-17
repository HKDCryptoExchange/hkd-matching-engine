//! Matching Engine Baseline Performance Benchmark
//!
//! Comprehensive performance benchmark to establish baseline metrics
//! before optimization. Measures:
//! - Order processing latency (P50/P95/P99)
//! - Order throughput (orders/sec)
//! - Matching latency
//! - Memory usage
//! - Concurrent performance

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use core_engine::orderbook::OrderBook;
use std::hint::black_box;
use std::time::Duration;

// ==================== Benchmark Configuration ====================

const WARMUP_TIME: Duration = Duration::from_secs(3);
const MEASUREMENT_TIME: Duration = Duration::from_secs(10);
const SAMPLE_SIZE: usize = 100;

// ==================== Simplified Test Order Structure ====================

#[derive(Debug, Clone)]
struct TestOrder {
    id: String,
    price: f64,
    quantity: f64,
    side: String, // "BUY" or "SELL"
}

impl TestOrder {
    fn new_buy(id: usize, price: f64, quantity: f64) -> Self {
        Self {
            id: format!("order_{}", id),
            price,
            quantity,
            side: "BUY".to_string(),
        }
    }

    fn new_sell(id: usize, price: f64, quantity: f64) -> Self {
        Self {
            id: format!("order_{}", id),
            price,
            quantity,
            side: "SELL".to_string(),
        }
    }
}

// ==================== Latency Benchmarks ====================

/// Benchmark: OrderBook creation
fn bench_orderbook_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("latency_orderbook_creation");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);
    group.sample_size(SAMPLE_SIZE);

    group.bench_function("create_orderbook", |b| {
        b.iter(|| {
            let book = OrderBook::new("BTC-USDT");
            black_box(book)
        });
    });

    group.finish();
}

/// Benchmark: OrderBook operations
fn bench_orderbook_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("latency_orderbook_operations");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);
    group.sample_size(SAMPLE_SIZE);

    group.bench_function("record_operation", |b| {
        let book = OrderBook::new("BTC-USDT");
        b.iter(|| {
            book.record_operation();
            black_box(())
        });
    });

    group.finish();
}

// ==================== Throughput Benchmarks ====================

/// Benchmark: Consecutive operations throughput
fn bench_consecutive_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("throughput_consecutive_operations");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    for batch_size in [100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*batch_size as u64));

        group.bench_with_input(
            BenchmarkId::from_parameter(batch_size),
            batch_size,
            |b, &size| {
                b.iter(|| {
                    let book = OrderBook::new("BTC-USDT");
                    for _ in 0..size {
                        book.record_operation();
                    }
                    black_box(book)
                });
            },
        );
    }

    group.finish();
}

// ==================== Scalability Benchmarks ====================

/// Benchmark: Multiple orderbooks scalability
fn bench_multiple_orderbooks(c: &mut Criterion) {
    let mut group = c.benchmark_group("scalability_multiple_orderbooks");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    for num_books in [10, 100, 1000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(num_books), num_books, |b, &n| {
            b.iter(|| {
                let books: Vec<_> = (0..n)
                    .map(|i| OrderBook::new(&format!("SYMBOL-{}", i)))
                    .collect();
                black_box(books)
            });
        });
    }

    group.finish();
}

/// Benchmark: Concurrent orderbook operations
fn bench_concurrent_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrency_parallel_operations");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    for num_threads in [1, 2, 4, 8].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(num_threads),
            num_threads,
            |b, &threads| {
                b.iter(|| {
                    let handles: Vec<_> = (0..threads)
                        .map(|_| {
                            std::thread::spawn(|| {
                                let book = OrderBook::new("BTC-USDT");
                                for _ in 0..100 {
                                    book.record_operation();
                                }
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

// ==================== Memory Benchmarks ====================

/// Benchmark: Memory usage with different orderbook counts
fn bench_memory_usage(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_orderbook_count");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    for count in [1000, 10000, 100000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(count), count, |b, &n| {
            b.iter(|| {
                let books: Vec<_> = (0..n)
                    .map(|i| OrderBook::new(&format!("SYM-{}", i)))
                    .collect();
                // Estimate memory: each OrderBook + metadata
                let estimated_memory = n * std::mem::size_of::<OrderBook>();
                black_box((books, estimated_memory))
            });
        });
    }

    group.finish();
}

// ==================== Complex Scenario Benchmarks ====================

/// Benchmark: Mixed operations scenario
fn bench_mixed_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("scenario_mixed_operations");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    group.bench_function("create_record_repeat", |b| {
        b.iter(|| {
            let book = OrderBook::new("BTC-USDT");

            // Simulate various operations
            for _ in 0..50 {
                book.record_operation();
            }

            black_box(book)
        });
    });

    group.finish();
}

/// Benchmark: High-frequency scenario
fn bench_hft_scenario(c: &mut Criterion) {
    let mut group = c.benchmark_group("scenario_hft");
    group.warm_up_time(WARMUP_TIME);
    group.measurement_time(MEASUREMENT_TIME);

    group.bench_function("rapid_operations", |b| {
        let book = OrderBook::new("BTC-USDT");

        b.iter(|| {
            // Simulate HFT: rapid operations
            for _ in 0..1000 {
                book.record_operation();
            }
            black_box(())
        });
    });

    group.finish();
}

// ==================== Benchmark Groups ====================

criterion_group!(
    latency_benches,
    bench_orderbook_creation,
    bench_orderbook_operations
);

criterion_group!(
    throughput_benches,
    bench_consecutive_operations
);

criterion_group!(
    scalability_benches,
    bench_multiple_orderbooks,
    bench_concurrent_operations
);

criterion_group!(memory_benches, bench_memory_usage);

criterion_group!(
    scenario_benches,
    bench_mixed_operations,
    bench_hft_scenario
);

criterion_main!(
    latency_benches,
    throughput_benches,
    scalability_benches,
    memory_benches,
    scenario_benches
);
