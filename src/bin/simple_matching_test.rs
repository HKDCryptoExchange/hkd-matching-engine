//! 撮合引擎简单测试

use pricelevel::{OrderId, OrderType, PriceLevel, Side, TimeInForce};
use std::time::Instant;

fn main() {
    println!("=== Peak Pilot 撮合引擎简单测试 ===");

    // 测试1: 基本PriceLevel功能
    test_price_level_basic();

    // 测试2: 订单操作
    test_order_operations();

    // 测试3: 性能测试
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
}

fn test_order_operations() {
    println!("\n--- 测试2: 订单操作 ---");

    let price_level = PriceLevel::new(1000);

    // 创建订单 - 使用正确的API
    let order = OrderType::Standard {
        id: OrderId::from_uuid(uuid::Uuid::new_v4()),
        price: 1000,
        quantity: 100,
        side: Side::Buy,
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    // 添加订单
    let added_order = price_level.add_order(order);

    println!("✓ 订单操作测试:");
    println!("  - 订单添加成功");
    println!("  - 价格级别: {}", price_level.price());
    println!("  - 总数量: {}", price_level.total_quantity());
    println!("  - 订单数量: {}", price_level.order_count());
}

fn test_performance() {
    println!("\n--- 测试3: 性能测试 ---");

    let iterations = 10000;
    let price_level = PriceLevel::new(1000);

    // 预热
    for i in 0..100 {
        let order = OrderType::Standard {
            id: OrderId::from_uuid(uuid::Uuid::new_v4()),
            price: 1000,
            quantity: 100,
            side: Side::Buy,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = price_level.add_order(order);
    }

    // 性能测试
    let start_time = Instant::now();

    for i in 0..iterations {
        let order = OrderType::Standard {
            id: OrderId::from_uuid(uuid::Uuid::new_v4()),
            price: 1000,
            quantity: 100,
            side: Side::Buy,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };
        let _ = price_level.add_order(order);
    }

    let duration = start_time.elapsed();

    println!("✓ 性能测试结果:");
    println!("  - 迭代次数: {}", iterations);
    println!("  - 耗时: {:?}", duration);
    println!(
        "  - 操作/秒: {:.2}",
        iterations as f64 / duration.as_secs_f64()
    );
    println!("  - 最终订单数: {}", price_level.order_count());
    println!("  - 最终总数量: {}", price_level.total_quantity());
}
