//! 简单的性能测试程序
use core_engine::OrderBook;
use pricelevel::{OrderId, Side, TimeInForce};
use std::time::Instant;

fn main() {
    println!("{}", "=".repeat(60));
    println!("Pricelevel 0.4.2 性能测试");
    println!("{}", "=".repeat(60));

    // 测试1: 单线程订单添加性能
    test_order_addition();

    // 测试2: 订单匹配性能
    test_order_matching();

    // 测试3: 订单取消性能
    test_order_cancellation();

    println!("{}", "=".repeat(60));
    println!("所有测试完成!");
    println!("{}", "=".repeat(60));
}

fn test_order_addition() {
    println!("\n[测试 1/3] 订单添加性能测试");
    println!("{}", "-".repeat(60));

    let book = OrderBook::new("BTC/USDT");
    let iterations = 100_000;

    let start = Instant::now();
    for i in 0..iterations {
        let side = if i % 2 == 0 { Side::Buy } else { Side::Sell };
        let price = 50000 + (i % 100);
        let _ = book.add_limit_order(
            OrderId::from_u64(i as u64),
            price,
            100,
            side,
            TimeInForce::Gtc,
        );
    }
    let duration = start.elapsed();

    let ops_per_sec = iterations as f64 / duration.as_secs_f64();
    let avg_latency_us = duration.as_micros() as f64 / iterations as f64;

    println!("订单数量: {}", iterations);
    println!("总耗时: {:.2?}", duration);
    println!("吞吐量: {:.0} ops/s", ops_per_sec);
    println!("平均延迟: {:.2} μs/op", avg_latency_us);
}

fn test_order_matching() {
    println!("\n[测试 2/3] 订单匹配性能测试");
    println!("{}", "-".repeat(60));

    let book = OrderBook::new("BTC/USDT");
    let iterations = 50_000;

    // 预填充订单簿
    for i in 0..iterations {
        let _ = book.add_limit_order(
            OrderId::from_u64(i as u64),
            50000 + (i % 50),
            100,
            Side::Sell,
            TimeInForce::Gtc,
        );
    }

    let start = Instant::now();
    for i in 0..iterations {
        let _ = book.submit_market_order(
            OrderId::from_u64(iterations as u64 + i as u64),
            10,
            Side::Buy,
        );
    }
    let duration = start.elapsed();

    let ops_per_sec = iterations as f64 / duration.as_secs_f64();
    let avg_latency_us = duration.as_micros() as f64 / iterations as f64;

    println!("订单数量: {}", iterations);
    println!("总耗时: {:.2?}", duration);
    println!("吞吐量: {:.0} ops/s", ops_per_sec);
    println!("平均延迟: {:.2} μs/op", avg_latency_us);
}

fn test_order_cancellation() {
    println!("\n[测试 3/3] 订单取消性能测试");
    println!("{}", "-".repeat(60));

    let book = OrderBook::new("BTC/USDT");
    let iterations = 50_000;

    // 添加订单
    let mut order_ids = Vec::new();
    for i in 0..iterations {
        let order_id = OrderId::from_u64(i as u64);
        let _ = book.add_limit_order(
            order_id,
            50000 + (i % 100),
            100,
            Side::Buy,
            TimeInForce::Gtc,
        );
        order_ids.push(order_id);
    }

    // 测试取消性能
    let start = Instant::now();
    for order_id in order_ids {
        let _ = book.cancel_order(order_id);
    }
    let duration = start.elapsed();

    let ops_per_sec = iterations as f64 / duration.as_secs_f64();
    let avg_latency_us = duration.as_micros() as f64 / iterations as f64;

    println!("订单数量: {}", iterations);
    println!("总耗时: {:.2?}", duration);
    println!("吞吐量: {:.0} ops/s", ops_per_sec);
    println!("平均延迟: {:.2} μs/op", avg_latency_us);
}
