use std::sync::Arc;
use std::time::Instant;
use tokio::time::{sleep, Duration};

use core_engine::orderbook::{
    BatchConfig, BatchProcessor, OrderBook, OrderValidator, SymbolConfig,
};
use pricelevel::{OrderId, OrderType, Side, TimeInForce};
use rust_decimal_macros::dec;

#[tokio::main]
async fn main() {
    println!("🚀 Peak Pilot 批量处理测试");
    println!("==================================================");

    // 创建订单簿
    let mut order_book = OrderBook::new("BTC/USDT");
    println!("✅ 创建订单簿: BTC/USDT");

    // 配置验证器
    let mut config = SymbolConfig::default();
    config.symbol = "BTC/USDT".to_string();
    config.min_price = dec!(10000); // 最小价格: 10,000
    config.max_price = dec!(10000000); // 最大价格: 10,000,000 （允许更大范围）
    config.min_quantity = dec!(0.00001);
    config.max_quantity = dec!(1000.0);
    config.allow_self_trade = false;

    order_book.update_validator_config("BTC/USDT", config);
    let order_book = Arc::new(order_book);
    println!("✅ 配置验证器完成");

    // 创建批量处理器
    let batch_config = BatchConfig {
        batch_size: 100,
        max_concurrent_tasks: 4,
        timeout_ms: 100,
        parallel_validation: true,
        parallel_processing: true,
    };

    let batch_processor = BatchProcessor::new(order_book.clone(), batch_config);
    println!("✅ 创建批量处理器");

    // 创建测试订单
    let mut orders = Vec::new();
    for i in 0..50 {
        let order = (
            OrderType::Standard {
                id: OrderId::from_u64(i + 1),
                side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
                price: 50000_00 + (i as u64 * 10), // 价格递增
                quantity: 100,                     // 1.0 BTC (以合理的精度表示)
                timestamp: i as u64,
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            },
            (i % 10) + 100, // user_id
        );
        orders.push(order);
    }

    println!("✅ 创建 {} 个测试订单", orders.len());

    // 测试批量处理
    println!("\n📋 开始批量处理测试...");
    let start_time = Instant::now();

    match batch_processor.batch_add_orders(orders).await {
        Ok(results) => {
            let elapsed = start_time.elapsed();
            println!("✅ 批量处理完成！");

            println!("\n📊 批量处理结果:");
            println!("   成功订单数: {}", results.successful_orders);
            println!("   失败订单数: {}", results.failed_orders);
            println!("   处理时间: {:.2}ms", elapsed.as_millis());
            println!("   TPS: {:.2}", results.tps);

            if !results.errors.is_empty() {
                println!("\n⚠️  处理错误:");
                for (i, error) in results.errors.iter().enumerate().take(5) {
                    println!("   {}: {:?}", i + 1, error);
                }
                if results.errors.len() > 5 {
                    println!("   ... 以及其他 {} 个错误", results.errors.len() - 5);
                }
            }
        },
        Err(e) => {
            println!("❌ 批量处理失败: {}", e);
        },
    }

    // 获取性能报告
    sleep(Duration::from_millis(100)).await;
    let performance_report = order_book.get_performance_report().await;

    println!("\n📊 性能监控报告:");
    println!(
        "   当前TPS: {:.2}",
        performance_report.tps_stats.current_tps
    );
    println!("   平均TPS: {:.2}", performance_report.tps_stats.avg_tps);
    println!(
        "   样本数量: {}",
        performance_report.latency_stats.sample_count
    );
    println!(
        "   平均延迟: {:.2}µs",
        performance_report.latency_stats.avg_us
    );
    println!(
        "   错误率: {:.4}%",
        performance_report.error_rate_stats.current_error_rate * 100.0
    );

    println!("\n🎉 批量处理测试完成!");
}
