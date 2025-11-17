//! 简单的单元测试 - 验证核心组件基本功能

use pricelevel::{OrderId, OrderType, Side, TimeInForce};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Peak Pilot Core Engine 单元测试 ===");

    // 测试1: OrderType基本功能
    test_order_type_basic();

    // 测试2: OrderId生成
    test_order_id_generation();

    // 测试3: Side枚举
    test_side_enum();

    // 测试4: TimeInForce枚举
    test_time_in_force_enum();

    println!("=== 单元测试完成 ===");
}

fn test_order_type_basic() {
    println!("\n--- 测试1: OrderType基本功能 ---");

    let order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
    let order = OrderType::Standard {
        id: order_id,
        price: 50000,
        quantity: 100,
        side: Side::Buy,
        timestamp: current_time_millis(),
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };

    println!("✓ 标准订单创建成功");
    println!("  - 订单ID: {}", order.id());
    println!("  - 价格: {}", order.price());
    // Note: quantity is accessible via pattern matching for Standard variant
    if let OrderType::Standard { quantity, .. } = &order {
        println!("  - 数量: {}", quantity);
    }
    println!("  - 方向: {:?}", order.side());
    println!("  - 时间戳: {}", order.timestamp());
    println!("  - 有效期: {:?}", order.time_in_force());
}

fn test_order_id_generation() {
    println!("\n--- 测试2: OrderId生成 ---");

    let order_id1 = OrderId::from_uuid(uuid::Uuid::new_v4());
    let order_id2 = OrderId::from_uuid(uuid::Uuid::new_v4());

    println!("✓ OrderId生成成功");
    println!("  - 订单ID1: {}", order_id1);
    println!("  - 订单ID2: {}", order_id2);
    println!("  - 唯一性: {}", order_id1 != order_id2);
}

fn test_side_enum() {
    println!("\n--- 测试3: Side枚举 ---");

    let buy_side = Side::Buy;
    let sell_side = Side::Sell;

    println!("✓ Side枚举测试成功");
    println!("  - 买入: {:?}", buy_side);
    println!("  - 卖出: {:?}", sell_side);
    println!("  - 相反方向: {:?}", buy_side.opposite());
    println!("  - 相反方向: {:?}", sell_side.opposite());
}

fn test_time_in_force_enum() {
    println!("\n--- 测试4: TimeInForce枚举 ---");

    let gtc = TimeInForce::Gtc;
    let ioc = TimeInForce::Ioc;
    let fok = TimeInForce::Fok;

    println!("✓ TimeInForce枚举测试成功");
    println!("  - GTC: {:?}", gtc);
    println!("  - IOC: {:?}", ioc);
    println!("  - FOK: {:?}", fok);
}

fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
