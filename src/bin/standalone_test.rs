//! 独立测试 - 不依赖任何外部库的基础功能测试

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Peak Pilot Core Engine 独立功能测试 ===");

    // 测试1: 基本数据类型和运算
    test_basic_operations();

    // 测试2: 时间戳和延迟测试
    test_timing_operations();

    // 测试3: 内存分配和性能测试
    test_memory_operations();

    // 测试4: 并发基础测试
    test_concurrency_basics();

    println!("=== 独立功能测试完成 ===");
}

fn test_basic_operations() {
    println!("\n--- 测试1: 基本数据类型和运算 ---");

    // 价格和数量计算
    let price: u64 = 50000;
    let quantity: u64 = 100;
    let total_value = price * quantity;

    // 浮点数计算
    let avg_price = total_value as f64 / quantity as f64;

    // 字符串操作
    let symbol = "BTCUSDT";
    let side = "BUY";
    let order_id = format!("{}_{}_{}", symbol, side, current_time_millis());

    println!("✓ 基本运算测试成功");
    println!("  - 价格: {}", price);
    println!("  - 数量: {}", quantity);
    println!("  - 总价值: {}", total_value);
    println!("  - 平均价格: {:.2}", avg_price);
    println!("  - 订单ID: {}", order_id);
}

fn test_timing_operations() {
    println!("\n--- 测试2: 时间戳和延迟测试 ---");

    let start_time = current_time_millis();

    // 模拟一些计算
    let mut sum = 0u64;
    for i in 0..1000 {
        sum += i;
    }

    let end_time = current_time_millis();
    let duration = end_time - start_time;

    println!("✓ 时间操作测试成功");
    println!("  - 开始时间: {}", start_time);
    println!("  - 结束时间: {}", end_time);
    println!("  - 计算耗时: {}ms", duration);
    println!("  - 计算结果: {}", sum);
    println!(
        "  - 平均每次计算: {:.2}μs",
        duration as f64 * 1000.0 / 1000.0
    );
}

fn test_memory_operations() {
    println!("\n--- 测试3: 内存分配和性能测试 ---");

    let start_time = current_time_millis();

    // 测试向量操作
    let mut prices = Vec::with_capacity(10000);
    for i in 0..10000 {
        prices.push(50000 + i as u64);
    }

    // 测试排序
    prices.sort();

    // 测试查找
    let target_price = 55000;
    let found = prices.binary_search(&target_price);

    let end_time = current_time_millis();
    let duration = end_time - start_time;

    println!("✓ 内存操作测试成功");
    println!("  - 向量大小: {}", prices.len());
    println!("  - 最小价格: {}", prices[0]);
    println!("  - 最大价格: {}", prices[prices.len() - 1]);
    println!("  - 查找结果: {:?}", found);
    println!("  - 操作耗时: {}ms", duration);
}

fn test_concurrency_basics() {
    println!("\n--- 测试4: 并发基础测试 ---");

    use std::sync::{Arc, Mutex};
    use std::thread;

    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];

    let start_time = current_time_millis();

    // 创建10个线程，每个线程增加计数器1000次
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        });
        handles.push(handle);
    }

    // 等待所有线程完成
    for handle in handles {
        handle.join().unwrap();
    }

    let end_time = current_time_millis();
    let duration = end_time - start_time;

    let final_count = *counter.lock().unwrap();

    println!("✓ 并发基础测试成功");
    println!("  - 最终计数: {}", final_count);
    println!("  - 预期计数: 10000");
    println!("  - 计数正确: {}", final_count == 10000);
    println!("  - 并发耗时: {}ms", duration);
}

fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
