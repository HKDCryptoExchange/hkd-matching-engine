//! 撮合引擎测试
//!
//! 测试撮合引擎的基本功能和性能

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use core_engine::orderbook::{OrderBook, OrderBookSnapshot};
use pricelevel::{OrderId, OrderType, Side, TimeInForce};

fn main() {
    println!("=== Peak Pilot 撮合引擎测试 ===");

    // 测试1: 基本订单匹配
    test_basic_matching();

    // 测试2: 高并发订单处理
    test_concurrent_orders();

    // 测试3: 性能基准测试
    test_performance_benchmark();

    // 测试4: 订单簿状态测试
    test_orderbook_state();

    println!("=== 所有测试完成 ===");
}

/// 测试基本订单匹配
fn test_basic_matching() {
    println!("\n--- 测试1: 基本订单匹配 ---");

    let orderbook = OrderBook::new("BTCUSDT");

    // 添加买单
    let buy_order_id = OrderId::new();
    let buy_order = OrderType::Standard {
        id: buy_order_id,
        price: 50000,
        quantity: 1000,
        side: Side::Buy,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    let result = orderbook.add_order(buy_order);

    match result {
        Ok(_) => println!(
            "✓ 买单添加成功: ID={:?}, 价格=50000, 数量=1000",
            buy_order_id
        ),
        Err(e) => println!("✗ 买单添加失败: {:?}", e),
    }

    // 添加卖单
    let sell_order_id = OrderId::new();
    let sell_order = OrderType::Standard {
        id: sell_order_id,
        price: 49000,
        quantity: 500,
        side: Side::Sell,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    let result = orderbook.add_order(sell_order);

    match result {
        Ok(_) => println!(
            "✓ 卖单添加成功: ID={:?}, 价格=49000, 数量=500",
            sell_order_id
        ),
        Err(e) => println!("✗ 卖单添加失败: {:?}", e),
    }

    // 添加市价单进行匹配
    let market_order_id = OrderId::new();
    let match_result = orderbook.match_order(
        market_order_id,
        Side::Buy,
        300,  // 数量
        None, // 市价单
    );

    match match_result {
        Ok(result) => {
            println!("✓ 订单匹配成功:");
            println!("  - 匹配数量: {}", result.executed_quantity());
            println!("  - 剩余数量: {}", result.remaining_quantity);
            println!("  - 交易数量: {}", result.transactions.len());
        },
        Err(e) => println!("✗ 订单匹配失败: {:?}", e),
    }

    // 获取订单簿快照
    let snapshot = orderbook.create_snapshot(10);
    println!("✓ 订单簿快照:");
    if let Some((bid_price, _)) = snapshot.best_bid() {
        println!("  - 最佳买价: {}", bid_price);
    } else {
        println!("  - 最佳买价: None");
    }
    if let Some((ask_price, _)) = snapshot.best_ask() {
        println!("  - 最佳卖价: {}", ask_price);
    } else {
        println!("  - 最佳卖价: None");
    }
    println!("  - 买单数量: {}", snapshot.bids.len());
    println!("  - 卖单数量: {}", snapshot.asks.len());
}

/// 测试高并发订单处理
fn test_concurrent_orders() {
    println!("\n--- 测试2: 高并发订单处理 ---");

    let orderbook = Arc::new(OrderBook::new("ETHUSDT"));
    let order_counter = Arc::new(AtomicU64::new(0));
    let match_counter = Arc::new(AtomicU64::new(0));

    let num_threads = 4;
    let orders_per_thread = 1000;

    let start_time = Instant::now();

    let mut handles = vec![];

    // 创建多个线程同时添加订单
    for thread_id in 0..num_threads {
        let orderbook = orderbook.clone();
        let order_counter = order_counter.clone();
        let match_counter = match_counter.clone();

        let handle = thread::spawn(move || {
            for i in 0..orders_per_thread {
                let order_id = OrderId::new();
                let side = if i % 2 == 0 { Side::Buy } else { Side::Sell };
                let price = 3000 + (i % 100) as u64; // 价格范围 3000-3099
                let quantity = 100 + (i % 50) as u64; // 数量范围 100-149

                // 添加订单
                let order = OrderType::Standard {
                    id: order_id,
                    price,
                    quantity,
                    side,
                    timestamp: chrono::Utc::now().timestamp_millis() as u64,
                    extra_fields: (),
                    time_in_force: TimeInForce::Gtc,
                };

                if let Ok(_) = orderbook.add_order(order) {
                    order_counter.fetch_add(1, Ordering::Relaxed);
                }

                // 尝试匹配
                let match_order_id = OrderId::new();
                if let Ok(result) = orderbook.match_order(
                    match_order_id,
                    if side == Side::Buy {
                        Side::Sell
                    } else {
                        Side::Buy
                    },
                    quantity / 2,
                    None,
                ) {
                    if result.executed_quantity() > 0 {
                        match_counter.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        });

        handles.push(handle);
    }

    // 等待所有线程完成
    for handle in handles {
        handle.join().unwrap();
    }

    let duration = start_time.elapsed();
    let total_orders = order_counter.load(Ordering::Relaxed);
    let total_matches = match_counter.load(Ordering::Relaxed);

    println!("✓ 并发测试完成:");
    println!("  - 线程数: {}", num_threads);
    println!("  - 每线程订单数: {}", orders_per_thread);
    println!("  - 总订单数: {}", total_orders);
    println!("  - 总匹配数: {}", total_matches);
    println!("  - 耗时: {:?}", duration);
    println!(
        "  - 订单/秒: {:.2}",
        total_orders as f64 / duration.as_secs_f64()
    );
    println!(
        "  - 匹配/秒: {:.2}",
        total_matches as f64 / duration.as_secs_f64()
    );
}

/// 测试性能基准
fn test_performance_benchmark() {
    println!("\n--- 测试3: 性能基准测试 ---");

    let orderbook = OrderBook::new("ADAUSDT");
    let iterations = 10000;

    // 预热
    for i in 0..100 {
        let order_id = OrderId::new();
        let order = OrderType::Standard {
            id: order_id,
            price: 1000 + i,
            quantity: 1000,
            side: Side::Buy,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = orderbook.add_order(order);
    }

    // 测试订单添加性能
    let start_time = Instant::now();
    for i in 0..iterations {
        let order_id = OrderId::new();
        let order = OrderType::Standard {
            id: order_id,
            price: 1000 + (i % 1000),
            quantity: 1000,
            side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = orderbook.add_order(order);
    }
    let add_duration = start_time.elapsed();

    // 测试订单匹配性能
    let start_time = Instant::now();
    for i in 0..iterations {
        let order_id = OrderId::new();
        let _ = orderbook.match_order(
            order_id,
            if i % 2 == 0 { Side::Buy } else { Side::Sell },
            100,
            None,
        );
    }
    let match_duration = start_time.elapsed();

    // 测试快照获取性能
    let start_time = Instant::now();
    for _ in 0..iterations {
        let _ = orderbook.create_snapshot(10);
    }
    let snapshot_duration = start_time.elapsed();

    println!("✓ 性能基准测试结果:");
    println!("  - 迭代次数: {}", iterations);
    println!(
        "  - 订单添加: {:?} ({:.2} ops/ms)",
        add_duration,
        iterations as f64 / add_duration.as_millis() as f64
    );
    println!(
        "  - 订单匹配: {:?} ({:.2} ops/ms)",
        match_duration,
        iterations as f64 / match_duration.as_millis() as f64
    );
    println!(
        "  - 快照获取: {:?} ({:.2} ops/ms)",
        snapshot_duration,
        iterations as f64 / snapshot_duration.as_millis() as f64
    );
}

/// 测试订单簿状态
fn test_orderbook_state() {
    println!("\n--- 测试4: 订单簿状态测试 ---");

    let orderbook = OrderBook::new("SOLUSDT");

    // 添加多个价格级别的订单
    let prices = vec![100, 101, 102, 103, 104];
    let quantities = vec![1000, 2000, 1500, 3000, 2500];

    for (i, &price) in prices.iter().enumerate() {
        let order_id = OrderId::new();
        let order = OrderType::Standard {
            id: order_id,
            price,
            quantity: quantities[i],
            side: Side::Buy,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = orderbook.add_order(order);
    }

    for (i, &price) in prices.iter().enumerate() {
        let order_id = OrderId::new();
        let order = OrderType::Standard {
            id: order_id,
            price: price + 5, // 卖单价格稍高
            quantity: quantities[i],
            side: Side::Sell,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = orderbook.add_order(order);
    }

    let snapshot = orderbook.create_snapshot(10);

    println!("✓ 订单簿状态:");
    println!("  - 交易对: {}", orderbook.symbol());

    let (best_bid_price, _) = snapshot.best_bid().unwrap_or((0, 0));
    let (best_ask_price, _) = snapshot.best_ask().unwrap_or((0, 0));

    println!("  - 最佳买价: {}", best_bid_price);
    println!("  - 最佳卖价: {}", best_ask_price);
    println!(
        "  - 价差: {}",
        best_ask_price.saturating_sub(best_bid_price)
    );
    println!("  - 买单级别数: {}", snapshot.bids.len());
    println!("  - 卖单级别数: {}", snapshot.asks.len());

    // 显示前5个买单级别
    println!("  - 买单深度:");
    for (i, level) in snapshot.bids.iter().take(5).enumerate() {
        println!(
            "    {}: 价格={}, 数量={}",
            i + 1,
            level.price,
            level.total_quantity()
        );
    }

    // 显示前5个卖单级别
    println!("  - 卖单深度:");
    for (i, level) in snapshot.asks.iter().take(5).enumerate() {
        println!(
            "    {}: 价格={}, 数量={}",
            i + 1,
            level.price,
            level.total_quantity()
        );
    }
}
