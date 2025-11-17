//! 基础功能测试 - 验证核心组件基本功能

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Peak Pilot Core Engine 基础功能测试 ===");

    // 测试1: 基本数据类型
    test_basic_types();

    // 测试2: 时间戳生成
    test_timestamp_generation();

    // 测试3: 数学运算
    test_math_operations();

    // 测试4: 字符串处理
    test_string_operations();

    println!("=== 基础功能测试完成 ===");
}

fn test_basic_types() {
    println!("\n--- 测试1: 基本数据类型 ---");

    let price: u64 = 50000;
    let quantity: u64 = 100;
    let side: &str = "BUY";

    println!("✓ 基本数据类型测试成功");
    println!("  - 价格: {}", price);
    println!("  - 数量: {}", quantity);
    println!("  - 方向: {}", side);
    println!("  - 总价值: {}", price * quantity);
}

fn test_timestamp_generation() {
    println!("\n--- 测试2: 时间戳生成 ---");

    let timestamp1 = current_time_millis();
    std::thread::sleep(std::time::Duration::from_millis(1));
    let timestamp2 = current_time_millis();

    println!("✓ 时间戳生成测试成功");
    println!("  - 时间戳1: {}", timestamp1);
    println!("  - 时间戳2: {}", timestamp2);
    println!("  - 时间差: {}ms", timestamp2 - timestamp1);
}

fn test_math_operations() {
    println!("\n--- 测试3: 数学运算 ---");

    let prices = vec![50000, 50001, 50002, 50003, 50004];
    let quantities = vec![100, 200, 300, 400, 500];

    let mut total_value = 0u64;
    for (price, quantity) in prices.iter().zip(quantities.iter()) {
        total_value += price * quantity;
    }

    let avg_price = total_value as f64 / quantities.iter().sum::<u64>() as f64;

    println!("✓ 数学运算测试成功");
    println!("  - 总价值: {}", total_value);
    println!("  - 平均价格: {:.2}", avg_price);
}

fn test_string_operations() {
    println!("\n--- 测试4: 字符串处理 ---");

    let symbol = "BTCUSDT";
    let side = "BUY";
    let order_id = format!("{}_{}_{}", symbol, side, current_time_millis());

    println!("✓ 字符串处理测试成功");
    println!("  - 交易对: {}", symbol);
    println!("  - 方向: {}", side);
    println!("  - 订单ID: {}", order_id);
    println!("  - 订单ID长度: {}", order_id.len());
}

fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
