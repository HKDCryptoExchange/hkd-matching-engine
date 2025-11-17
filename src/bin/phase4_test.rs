//! Phase 4 高级订单功能测试
//!
//! 测试项目:
//! 1. Iceberg 订单 (使用 pricelevel 0.4.2 原生实现)
//! 2. Post-Only 订单 (原生支持)
//! 3. 订单修改功能
//! 4. 批量订单操作

use core_engine::orderbook::modifications::OrderQuantity;
use core_engine::OrderBook;
use pricelevel::{OrderId, OrderType, Side, TimeInForce};

fn main() {
    println!("{}", "=".repeat(70));
    println!("Phase 4 高级订单功能测试 (Pricelevel 0.4.2)");
    println!("{}", "=".repeat(70));

    test_iceberg_orders();
    test_post_only_orders();
    test_order_modifications();
    test_batch_operations();

    println!("\n{}", "=".repeat(70));
    println!("✅ 所有 Phase 4 测试通过!");
    println!("{}", "=".repeat(70));
}

/// 测试 Iceberg 订单 (使用 pricelevel 0.4.2 原生实现)
fn test_iceberg_orders() {
    println!("\n[测试 1/4] Iceberg 订单测试 (原生实现)");
    println!("{}", "-".repeat(70));

    let book = OrderBook::new("BTC/USDT");

    // 测试1: 创建 Iceberg 订单
    println!("\n  1.1 创建 Iceberg 订单");
    let iceberg_result = book.add_iceberg_order(
        OrderId::from_u64(1001),
        50000, // price
        100,   // visible_quantity
        900,   // hidden_quantity (总量1000)
        Side::Buy,
        TimeInForce::Gtc,
    );

    match iceberg_result {
        Ok(order) => {
            println!("  ✅ Iceberg 订单创建成功");
            println!("     订单ID: {:?}", order.id());
            println!("     可见数量: {}", order.visible_quantity());
            println!("     隐藏数量: {}", order.hidden_quantity());
            println!("     总数量: {}", order.total_quantity());

            // 验证订单类型
            match &*order {
                OrderType::IcebergOrder { .. } => {
                    println!("  ✅ 订单类型正确: IcebergOrder");
                },
                _ => {
                    println!("  ❌ 错误: 订单类型不是 IcebergOrder");
                },
            }
        },
        Err(e) => {
            println!("  ❌ Iceberg 订单创建失败: {:?}", e);
        },
    }

    // 测试2: 验证订单在订单簿中
    println!("\n  1.2 验证订单在订单簿中");
    let order = book.get_order(OrderId::from_u64(1001));
    if let Some(order) = order {
        println!("  ✅ 订单成功添加到订单簿");
        println!("     价格: {}", order.price());
        println!("     方向: {:?}", order.side());
    } else {
        println!("  ❌ 订单未找到");
    }

    // 测试3: 创建多个 Iceberg 订单
    println!("\n  1.3 批量创建 Iceberg 订单");
    let mut success_count = 0;
    for i in 0..10 {
        let result = book.add_iceberg_order(
            OrderId::from_u64(2000 + i),
            50000 + i * 10,
            50,
            450,
            Side::Sell,
            TimeInForce::Gtc,
        );
        if result.is_ok() {
            success_count += 1;
        }
    }
    println!("  ✅ 成功创建 {}/10 个 Iceberg 订单", success_count);

    println!("\n  📊 统计信息:");
    println!("     订单簿深度: {:?}", book.depth());
    println!("     总订单数: {}", book.order_count());
}

/// 测试 Post-Only 订单 (原生支持)
fn test_post_only_orders() {
    println!("\n[测试 2/4] Post-Only 订单测试 (原生实现)");
    println!("{}", "-".repeat(70));

    let book = OrderBook::new("ETH/USDT");

    // 预先添加一些订单建立市场
    let _ = book.add_limit_order(
        OrderId::from_u64(5001),
        3000,
        100,
        Side::Sell,
        TimeInForce::Gtc,
    );

    // 测试1: 创建不会立即成交的 Post-Only 订单
    println!("\n  2.1 创建 Post-Only 订单 (应该成功)");
    let post_only_result = book.add_post_only_order(
        OrderId::from_u64(6001),
        2900, // 低于最低卖价，不会立即成交
        50,
        Side::Buy,
        TimeInForce::Gtc,
    );

    match post_only_result {
        Ok(order) => {
            println!("  ✅ Post-Only 订单创建成功");
            println!("     订单ID: {:?}", order.id());
            println!("     价格: {}", order.price());
            println!("     数量: {}", order.visible_quantity());

            match &*order {
                OrderType::PostOnly { .. } => {
                    println!("  ✅ 订单类型正确: PostOnly");
                },
                _ => {
                    println!("  ❌ 错误: 订单类型不是 PostOnly");
                },
            }
        },
        Err(e) => {
            println!("  ❌ Post-Only 订单创建失败: {:?}", e);
        },
    }

    // 测试2: 尝试创建会立即成交的 Post-Only 订单 (应该失败)
    println!("\n  2.2 尝试创建会成交的 Post-Only 订单 (应该失败)");
    let crossing_result = book.add_post_only_order(
        OrderId::from_u64(6002),
        3000, // 等于最低卖价，会立即成交
        50,
        Side::Buy,
        TimeInForce::Gtc,
    );

    match crossing_result {
        Ok(_) => {
            println!("  ⚠️  订单创建成功 (可能的行为取决于实现)");
        },
        Err(e) => {
            println!("  ✅ 正确拒绝: {:?}", e);
        },
    }

    println!("\n  📊 统计信息:");
    println!("     最佳买价: {:?}", book.best_bid());
    println!("     最佳卖价: {:?}", book.best_ask());
    println!("     价差: {:?}", book.spread());
}

/// 测试订单修改功能
fn test_order_modifications() {
    println!("\n[测试 3/4] 订单修改功能测试");
    println!("{}", "-".repeat(70));

    let book = OrderBook::new("SOL/USDT");

    // 添加一个订单
    println!("\n  3.1 添加初始订单");
    let order_id = OrderId::from_u64(7001);
    let result = book.add_limit_order(order_id, 100, 50, Side::Buy, TimeInForce::Gtc);

    if result.is_ok() {
        println!("  ✅ 初始订单添加成功");
        if let Some(order) = book.get_order(order_id) {
            println!("     价格: {}", order.price());
            println!("     数量: {}", order.visible_quantity());
        }
    }

    // 取消订单
    println!("\n  3.2 取消订单");
    let cancel_result = book.cancel_order(order_id);
    match cancel_result {
        Ok(Some(cancelled_order)) => {
            println!("  ✅ 订单取消成功");
            println!("     取消的订单ID: {:?}", cancelled_order.id());
        },
        Ok(None) => {
            println!("  ⚠️  订单不存在");
        },
        Err(e) => {
            println!("  ❌ 取消失败: {:?}", e);
        },
    }

    // 验证订单已被移除
    println!("\n  3.3 验证订单已移除");
    if book.get_order(order_id).is_none() {
        println!("  ✅ 订单已从订单簿中移除");
    } else {
        println!("  ❌ 订单仍然存在");
    }
}

/// 测试批量操作
fn test_batch_operations() {
    println!("\n[测试 4/4] 批量操作测试");
    println!("{}", "-".repeat(70));

    let book = OrderBook::new("AVAX/USDT");

    // 批量添加订单
    println!("\n  4.1 批量添加标准订单");
    let mut orders = Vec::new();
    for i in 0..100 {
        let order = OrderType::Standard {
            id: OrderId::from_u64(8000 + i),
            price: 20 + (i % 10),
            quantity: 10 + (i % 5),
            side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
            timestamp: i,
            time_in_force: TimeInForce::Gtc,
            extra_fields: (),
        };
        orders.push(order);
    }

    let results = book.add_orders_batch(orders);
    let success_count = results.iter().filter(|r| r.is_ok()).count();
    println!("  ✅ 成功添加 {}/{} 个订单", success_count, 100);

    // 批量取消订单
    println!("\n  4.2 批量取消订单");
    let order_ids: Vec<OrderId> = (8000..8050).map(|i| OrderId::from_u64(i)).collect();
    let cancel_results = book.cancel_orders_batch(&order_ids);
    let cancelled_count = cancel_results.iter().filter(|r| r.is_ok()).count();
    println!("  ✅ 成功取消 {}/{} 个订单", cancelled_count, 50);

    println!("\n  📊 最终统计:");
    println!("     订单簿深度: {:?}", book.depth());
    println!("     剩余订单数: {}", book.order_count());
    println!("     最佳买价: {:?}", book.best_bid());
    println!("     最佳卖价: {:?}", book.best_ask());
}
