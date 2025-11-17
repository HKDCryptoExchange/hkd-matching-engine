//! Performance demonstration for SIMD, Memory Pool, and Batch optimizations
//!
//! Run with: cargo run --release --example performance_demo

use core_engine::orderbook::{OrderBook, BatchProcessor, BatchConfig};
use core_engine::orderbook::{OptimizationMetricsCollector, RayonBatchProcessor, RayonBatchConfig};
use pricelevel::{OrderType, OrderId, Side, TimeInForce};
use std::sync::Arc;
use std::time::Instant;

fn main() {
    println!("=======================================================");
    println!("  Matching Engine Performance Demonstration");
    println!("  Apple M1 Pro 10-Core | ARM64 NEON Optimizations");
    println!("=======================================================\n");

    // Test 1: SIMD Operations
    test_simd_operations();

    // Test 2: Memory Pool Performance
    test_memory_pool();

    // Test 3: Batch Processing
    test_batch_processing();

    // Test 4: Rayon Parallel Processing
    test_rayon_parallel();

    println!("\n=======================================================");
    println!("  Performance Testing Complete");
    println!("=======================================================");
}

fn test_simd_operations() {
    use core_engine::orderbook::simd_helpers::simd_find_max_price;

    println!("📊 Test 1: SIMD Price Search Operations");
    println!("-------------------------------------------------------");

    let sizes = vec![100, 1000, 10000, 50000];

    for size in sizes {
        let prices: Vec<u64> = (0..size).map(|i| 50000_00 + (i * 10)).collect();

        // Warmup
        for _ in 0..100 {
            let _ = simd_find_max_price(&prices);
        }

        // SIMD test
        let iterations = 10000;
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = std::hint::black_box(simd_find_max_price(&prices));
        }
        let simd_time = start.elapsed();

        // Scalar test
        let start = Instant::now();
        for _ in 0..iterations {
            let _ = std::hint::black_box(prices.iter().max());
        }
        let scalar_time = start.elapsed();

        let simd_ns = simd_time.as_nanos() as f64 / iterations as f64;
        let scalar_ns = scalar_time.as_nanos() as f64 / iterations as f64;
        let speedup = scalar_ns / simd_ns;

        println!("  Size: {:6} | SIMD: {:7.2}ns | Scalar: {:7.2}ns | Speedup: {:.2}x",
            size, simd_ns, scalar_ns, speedup);
    }

    println!();
}

fn test_memory_pool() {
    println!("💾 Test 2: Memory Pool Optimization");
    println!("-------------------------------------------------------");

    let orderbook = Arc::new(OrderBook::new("BTC-USDT"));
    let _metrics = OptimizationMetricsCollector::new();

    // Create test orders
    let order_count = 10000;
    let mut orders = Vec::new();

    for i in 0..order_count {
        let order = OrderType::Standard {
            id: OrderId::from_u64(i + 1),
            side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
            price: 50000 + ((i % 100) * 10), // Price in range 50000-50990
            quantity: 100,
            timestamp: i,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        orders.push(order);
    }

    let start = Instant::now();
    for order in orders {
        let _ = orderbook.add_order(order);
    }
    let elapsed = start.elapsed();

    let tps = order_count as f64 / elapsed.as_secs_f64();

    println!("  Orders processed: {}", order_count);
    println!("  Total time: {:?}", elapsed);
    println!("  Throughput: {:.0} orders/sec", tps);
    println!("  Avg latency: {:.2} µs/order", elapsed.as_micros() as f64 / order_count as f64);
    println!();
}

fn test_batch_processing() {
    println!("📦 Test 3: Batch Processing Performance");
    println!("-------------------------------------------------------");

    let orderbook = Arc::new(OrderBook::new("BTC-USDT"));
    let config = BatchConfig {
        batch_size: 5000,
        max_concurrent_tasks: 10,
        parallel_validation: true,
        parallel_processing: false,
        timeout_ms: 10000,
    };
    let processor = BatchProcessor::new(orderbook.clone(), config);

    let batch_sizes = vec![100, 500, 1000, 5000];

    for batch_size in batch_sizes {
        let mut orders = Vec::new();
        for i in 0..batch_size {
            let order = OrderType::Standard {
                id: OrderId::from_u64(i + 1),
                side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                price: 50000 + ((i % 100) * 10), // Price in range 50000-50990
                quantity: 100, // Quantity 100
                timestamp: i,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            orders.push((order, i + 100)); // (order, user_id)
        }

        let start = Instant::now();
        let result = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(processor.batch_add_orders(orders));
        let elapsed = start.elapsed();

        if let Ok(result) = result {
            let tps = result.successful_orders as f64 / elapsed.as_secs_f64();
            println!("  Batch size: {:5} | Success: {:5} | TPS: {:8.0} | Time: {:?}",
                batch_size, result.successful_orders, tps, elapsed);
        }
    }

    println!();
}

fn test_rayon_parallel() {
    println!("⚡ Test 4: Rayon Parallel Processing");
    println!("-------------------------------------------------------");

    let orderbook = Arc::new(OrderBook::new("BTC-USDT"));
    let config = RayonBatchConfig::default();
    let processor = RayonBatchProcessor::new(orderbook.clone(), config);

    let batch_sizes = vec![100, 500, 1000, 5000];

    for batch_size in batch_sizes {
        let mut orders = Vec::new();
        for i in 0..batch_size {
            let order = OrderType::Standard {
                id: OrderId::from_u64(100000 + i + 1),
                side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                price: 50000 + ((i % 100) * 10), // Price in range 50000-50990
                quantity: 100,
                timestamp: i,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            orders.push((order, i + 100));
        }

        let start = Instant::now();
        let result = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(processor.batch_add_orders_parallel(orders, "BTC-USDT"));
        let elapsed = start.elapsed();

        if let Ok(result) = result {
            println!("  Batch: {:5} | Success: {:5} | TPS: {:8.0} | Efficiency: {:5.1}% | Time: {:?}",
                batch_size, result.successful_orders, result.tps,
                result.parallel_efficiency, elapsed);
        }
    }

    println!();
}
