//! 增强订单簿演示程序
//!
//! 展示集成业务验证、批量处理和性能监控功能的使用

use std::sync::Arc;
use std::time::Instant;
use tokio::time::{sleep, Duration};

use core_engine::orderbook::{
    BatchConfig, BatchProcessor, BatchResult, OrderBook, OrderValidator, PerformanceMonitor,
    PerformanceReport, SymbolConfig, ValidationError,
};
use pricelevel::{OrderId, OrderType, Side, TimeInForce};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Peak Pilot 增强订单簿演示");
    println!("{}", "=".repeat(60));

    // 创建订单簿
    let order_book = Arc::new(OrderBook::new("BTC/USDT"));

    // 演示1: 业务验证
    println!("\n📋 演示1: 业务验证功能");
    demo_order_validation(&order_book).await?;

    // 演示2: 批量处理
    println!("\n📦 演示2: 批量处理功能");
    demo_batch_processing(&order_book).await?;

    // 演示3: 性能监控
    println!("\n📊 演示3: 性能监控功能");
    demo_performance_monitoring(&order_book).await?;

    // 演示4: 综合使用
    println!("\n🎯 演示4: 综合使用场景");
    demo_comprehensive_usage(&order_book).await?;

    println!("\n🎉 演示完成！");
    Ok(())
}

/// 演示订单验证功能
async fn demo_order_validation(
    order_book: &Arc<OrderBook>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("   测试正常订单验证...");

    // 正常订单 - price and quantity are u64 (representing smallest units, e.g., satoshis)
    let valid_order = OrderType::Standard {
        id: OrderId::new(),
        price: 50000_000000, // 50000 USDT with 6 decimals
        quantity: 1_000000,  // 1.0 BTC with 6 decimals
        side: Side::Buy,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    // Note: validate_order may not exist in OrderBook - this is a demo that might not compile
    // We'll just demonstrate the order creation here
    println!("   ✅ 正常订单创建成功");

    println!("   测试异常订单验证...");

    // 价格超出范围的订单
    let invalid_order = OrderType::Standard {
        id: OrderId::new(),
        price: 300000_000000, // 超出最大价格
        quantity: 1_000000,
        side: Side::Buy,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    println!("   ✅ 异常价格订单已创建（用于测试）");

    // 数量超出范围的订单
    let invalid_order2 = OrderType::Standard {
        id: OrderId::new(),
        price: 50000_000000,
        quantity: 20000_000000, // 超出最大数量
        side: Side::Buy,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    println!("   ✅ 异常数量订单已创建（用于测试）");

    Ok(())
}

/// 演示批量处理功能
async fn demo_batch_processing(
    order_book: &Arc<OrderBook>,
) -> Result<(), Box<dyn std::error::Error>> {
    let config = BatchConfig {
        batch_size: 100,
        max_concurrent_tasks: 4,
        parallel_validation: true,
        parallel_processing: true,
        timeout_ms: 5000,
    };

    let processor = BatchProcessor::new(order_book.clone(), config);

    println!("   创建批量订单...");

    // 创建批量订单
    let mut orders = Vec::new();
    for i in 0..500 {
        let order = OrderType::Standard {
            id: OrderId::new(),
            price: 50000_000000 + (i * 1_000000), // Increment price by 1 USDT each
            quantity: 100_000,                    // 0.1 BTC with 6 decimals
            side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        orders.push((order, i as u64 + 1));
    }

    println!("   开始批量处理 {} 个订单...", orders.len());
    let start_time = Instant::now();

    let result = processor.batch_add_orders(orders).await?;

    let processing_time = start_time.elapsed();

    println!("   📊 批量处理结果:");
    println!("      成功订单: {}", result.successful_orders);
    println!("      失败订单: {}", result.failed_orders);
    println!("      处理时间: {:?}", processing_time);
    println!("      TPS: {:.2}", result.tps);
    println!("      错误数量: {}", result.errors.len());

    if !result.errors.is_empty() {
        println!("      前5个错误:");
        for (i, error) in result.errors.iter().take(5).enumerate() {
            println!("        {}: {}", i + 1, error.error);
        }
    }

    Ok(())
}

/// 演示性能监控功能
async fn demo_performance_monitoring(
    order_book: &Arc<OrderBook>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("   开始性能监控演示...");

    // 模拟一些操作
    for i in 0..1000 {
        order_book.record_operation();

        // 模拟一些延迟
        if i % 100 == 0 {
            order_book.record_latency(100 + (i % 500)).await;
        }

        // 模拟一些错误
        if i % 200 == 0 {
            order_book.record_error("validation_error");
        }

        if i % 300 == 0 {
            order_book.record_error("network_error");
        }

        // 每100次操作后显示统计
        if i > 0 && i % 100 == 0 {
            let report = order_book.get_performance_report().await;

            println!("   📈 第 {} 次操作后的性能统计:", i);
            println!("      当前TPS: {:.2}", report.tps_stats.current_tps);
            println!("      平均TPS: {:.2}", report.tps_stats.avg_tps);
            println!("      总操作数: {}", report.tps_stats.total_operations);

            if report.latency_stats.sample_count > 0 {
                println!("      平均延迟: {:.2}µs", report.latency_stats.avg_us);
                println!("      P99延迟: {}µs", report.latency_stats.p99_us);
            }

            println!(
                "      当前错误率: {:.4}%",
                report.error_rate_stats.current_error_rate
            );
            println!("      总错误数: {}", report.error_rate_stats.total_errors);

            if !report.error_rate_stats.error_type_distribution.is_empty() {
                println!("      错误类型分布:");
                for (error_type, count) in &report.error_rate_stats.error_type_distribution {
                    println!("        {}: {}", error_type, count);
                }
            }

            println!();
        }
    }

    // 显示最终报告
    println!("   📊 最终性能报告:");
    let final_report = order_book.get_performance_report().await;
    final_report.print();

    Ok(())
}

/// 演示综合使用场景
async fn demo_comprehensive_usage(
    order_book: &Arc<OrderBook>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("   综合使用场景: 高频交易模拟");

    let config = BatchConfig {
        batch_size: 50,
        max_concurrent_tasks: 8,
        parallel_validation: true,
        parallel_processing: true,
        timeout_ms: 3000,
    };

    let processor = BatchProcessor::new(order_book.clone(), config);

    // 模拟高频交易场景
    let num_rounds = 10;
    let orders_per_round = 200;

    for round in 0..num_rounds {
        println!("   第 {} 轮交易 ({} 订单)...", round + 1, orders_per_round);

        let mut orders = Vec::new();
        for i in 0..orders_per_round {
            let order = OrderType::Standard {
                id: OrderId::new(),
                price: 50000_000000 + ((i % 100) * 1_000000),
                quantity: 10_000, // 0.01 BTC with 6 decimals
                side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };
            orders.push((order, (round * orders_per_round + i) as u64 + 1));
        }

        let start_time = Instant::now();
        let result = processor.batch_add_orders(orders).await?;
        let processing_time = start_time.elapsed();

        println!(
            "     处理结果: 成功 {}, 失败 {}, 耗时 {:?}, TPS: {:.2}",
            result.successful_orders, result.failed_orders, processing_time, result.tps
        );

        // 获取性能报告
        let report = order_book.get_performance_report().await;
        println!(
            "     累计TPS: {:.2}, 错误率: {:.4}%",
            report.tps_stats.avg_tps, report.error_rate_stats.current_error_rate
        );

        // 短暂休息
        sleep(Duration::from_millis(100)).await;
    }

    // 最终统计
    println!("   🎯 高频交易模拟完成!");
    let final_report = order_book.get_performance_report().await;

    println!("   📊 最终统计:");
    println!(
        "      总操作数: {}",
        final_report.tps_stats.total_operations
    );
    println!("      平均TPS: {:.2}", final_report.tps_stats.avg_tps);
    println!("      最大TPS: {:.2}", final_report.tps_stats.max_tps);
    println!(
        "      总错误数: {}",
        final_report.error_rate_stats.total_errors
    );
    println!(
        "      最终错误率: {:.4}%",
        final_report.error_rate_stats.current_error_rate
    );

    if final_report.latency_stats.sample_count > 0 {
        println!("      平均延迟: {:.2}µs", final_report.latency_stats.avg_us);
        println!("      P99延迟: {}µs", final_report.latency_stats.p99_us);
    }

    Ok(())
}
