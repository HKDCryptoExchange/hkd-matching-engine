//! PriceLevel库基础功能测试

use pricelevel::PriceLevel;
use std::time::Instant;

fn main() {
    println!("=== Peak Pilot PriceLevel库测试 ===");

    // 测试1: 基本PriceLevel功能
    test_price_level_basic();

    // 测试2: 性能测试
    test_performance();

    println!("=== 测试完成 ===");
}

fn test_price_level_basic() {
    println!("\n--- 测试1: PriceLevel基本功能 ---");

    // 创建价格级别
    let price_level = PriceLevel::new(1000);

    println!("✓ 价格级别创建成功");
    println!("  - 价格: {}", price_level.price());
    println!("  - 总数量: {}", price_level.total_quantity());
    println!("  - 订单数量: {}", price_level.order_count());

    // 测试价格级别的其他方法
    println!("  - 价格级别信息: {:?}", price_level);
}

fn test_performance() {
    println!("\n--- 测试2: 性能测试 ---");

    let iterations = 100000;

    // 测试创建价格级别的性能
    let start_time = Instant::now();

    for i in 0..iterations {
        let price_level = PriceLevel::new(1000 + (i % 1000));
        let _ = price_level.price();
        let _ = price_level.total_quantity();
        let _ = price_level.order_count();
    }

    let duration = start_time.elapsed();

    println!("✓ 性能测试结果:");
    println!("  - 迭代次数: {}", iterations);
    println!("  - 耗时: {:?}", duration);
    println!(
        "  - 操作/秒: {:.2}",
        iterations as f64 / duration.as_secs_f64()
    );
    println!(
        "  - 平均延迟: {:.2}μs",
        duration.as_micros() as f64 / iterations as f64
    );
}
