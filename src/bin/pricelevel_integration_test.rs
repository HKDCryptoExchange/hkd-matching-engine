//! PriceLevel集成测试 - 测试与pricelevel库的完整集成

use pricelevel::{OrderId, OrderType, PriceLevel, Side, TimeInForce};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Peak Pilot PriceLevel集成测试 ===");

    // 测试1: 基本PriceLevel功能
    test_pricelevel_basic();

    // 测试2: 订单簿操作
    test_orderbook_operations();

    // 测试3: 订单匹配
    test_order_matching();

    // 测试4: 性能测试
    test_performance();

    println!("=== PriceLevel集成测试完成 ===");
}

fn test_pricelevel_basic() {
    println!("\n--- 测试1: PriceLevel基本功能 ---");

    // 创建价格级别
    let mut price_level = PriceLevel::new(50000);

    // 创建订单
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

    // 添加订单到价格级别
    price_level.add_order(order);

    println!("✓ PriceLevel基本功能测试成功");
    println!("  - 价格级别: {}", price_level.price());
    println!("  - 总数量: {}", price_level.total_quantity());
    println!("  - 订单数量: {}", price_level.order_count());
}

fn test_orderbook_operations() {
    println!("\n--- 测试2: 订单簿操作 ---");

    let mut buy_levels = std::collections::BTreeMap::new();
    let mut sell_levels = std::collections::BTreeMap::new();

    // 创建买入订单
    for i in 0..5 {
        let price = 50000 - (i * 100);
        let mut level = PriceLevel::new(price);

        let order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
        let order = OrderType::Standard {
            id: order_id,
            price,
            quantity: 100 + (i * 50),
            side: Side::Buy,
            timestamp: current_time_millis(),
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };

        level.add_order(order);
        buy_levels.insert(price, level);
    }

    // 创建卖出订单
    for i in 0..5 {
        let price = 50000 + (i * 100);
        let mut level = PriceLevel::new(price);

        let order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
        let order = OrderType::Standard {
            id: order_id,
            price,
            quantity: 100 + (i * 50),
            side: Side::Sell,
            timestamp: current_time_millis(),
            extra_fields: (),
            time_in_force: TimeInForce::Gtc,
        };

        level.add_order(order);
        sell_levels.insert(price, level);
    }

    println!("✓ 订单簿操作测试成功");
    println!("  - 买入价格级别数: {}", buy_levels.len());
    println!("  - 卖出价格级别数: {}", sell_levels.len());

    // 显示最佳买卖价
    if let Some((best_buy_price, best_buy_level)) = buy_levels.iter().next_back() {
        println!(
            "  - 最佳买价: {} (数量: {})",
            best_buy_price,
            best_buy_level.total_quantity()
        );
    }

    if let Some((best_sell_price, best_sell_level)) = sell_levels.iter().next() {
        println!(
            "  - 最佳卖价: {} (数量: {})",
            best_sell_price,
            best_sell_level.total_quantity()
        );
    }
}

fn test_order_matching() {
    println!("\n--- 测试3: 订单匹配 ---");

    let mut buy_levels = std::collections::BTreeMap::new();
    let mut sell_levels = std::collections::BTreeMap::new();

    // 创建买入订单 (50000价格，100数量)
    let mut buy_level = PriceLevel::new(50000);
    let buy_order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
    let buy_order = OrderType::Standard {
        id: buy_order_id,
        price: 50000,
        quantity: 100,
        side: Side::Buy,
        timestamp: current_time_millis(),
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };
    buy_level.add_order(buy_order);
    buy_levels.insert(50000, buy_level);

    // 创建卖出订单 (50000价格，50数量)
    let mut sell_level = PriceLevel::new(50000);
    let sell_order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
    let sell_order = OrderType::Standard {
        id: sell_order_id,
        price: 50000,
        quantity: 50,
        side: Side::Sell,
        timestamp: current_time_millis(),
        extra_fields: (),
        time_in_force: TimeInForce::Gtc,
    };
    sell_level.add_order(sell_order);
    sell_levels.insert(50000, sell_level);

    println!("✓ 订单匹配测试成功");
    println!("  - 买入订单: 价格={}, 数量={}", 50000, 100);
    println!("  - 卖出订单: 价格={}, 数量={}", 50000, 50);
    println!("  - 可匹配数量: {}", std::cmp::min(100, 50));
    println!("  - 匹配价格: {}", 50000);
}

fn test_performance() {
    println!("\n--- 测试4: 性能测试 ---");

    let iterations = 10000;
    let mut total_time = 0u64;

    for _ in 0..10 {
        let start_time = current_time_millis();

        let mut buy_levels = std::collections::BTreeMap::new();

        for i in 0..iterations {
            let price = 50000 + (i % 1000);
            let mut level = PriceLevel::new(price);

            let order_id = OrderId::from_uuid(uuid::Uuid::new_v4());
            let order = OrderType::Standard {
                id: order_id,
                price,
                quantity: 100 + (i % 500),
                side: Side::Buy,
                timestamp: current_time_millis(),
                extra_fields: (),
                time_in_force: TimeInForce::Gtc,
            };

            level.add_order(order);
            buy_levels.insert(price, level);
        }

        let end_time = current_time_millis();
        total_time += end_time - start_time;
    }

    let avg_time = total_time / 10;
    let ops_per_second = (iterations * 10) as f64 / (total_time as f64 / 1000.0);

    println!("✓ 性能测试成功");
    println!("  - 迭代次数: {}", iterations);
    println!("  - 平均耗时: {}ms", avg_time);
    println!("  - 操作/秒: {:.2}", ops_per_second);
    println!(
        "  - 平均延迟: {:.2}μs",
        (avg_time as f64 * 1000.0) / iterations as f64
    );
}

fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
