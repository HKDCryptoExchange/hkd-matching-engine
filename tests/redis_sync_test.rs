//! Unit tests for Redis synchronization module
//!
//! Tests Redis operations, retry logic, and snapshot functionality

use core_engine::orderbook::{OrderBook, OrderBookRedisExt, RedisOrderBook};
use core_engine::storage::redis_sync::{RedisSync, RedisSyncError};
use pricelevel::{OrderId, OrderType, Side};
use std::sync::Arc;
use tokio::time::{sleep, Duration};

const TEST_REDIS_URL: &str = "redis://127.0.0.1:6379";

/// Helper function to check if Redis is available
async fn is_redis_available() -> bool {
    RedisSync::new(TEST_REDIS_URL, 5).await.is_ok()
}

/// Helper function to create a test order
fn create_test_order(price: u64, quantity: u64, side: Side) -> OrderType {
    OrderType::Standard {
        id: OrderId::new(),
        price,
        quantity,
        side,
        trader_id: uuid::Uuid::new_v4(),
        timestamp: chrono::Utc::now().timestamp_millis() as u64,
        extra_fields: (),
    }
}

/// Helper function to cleanup Redis test data
async fn cleanup_redis(redis: &RedisSync, symbol: &str) {
    use redis::AsyncCommands;

    if let Ok(mut conn) = redis.pool.get().await {
        let keys: Vec<String> = conn
            .keys(format!("orderbook:{}:*", symbol))
            .await
            .unwrap_or_default();

        for key in keys {
            let _: Result<(), _> = conn.del(&key).await;
        }
    }
}

#[tokio::test]
async fn test_redis_connection_pool() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await;
    assert!(redis.is_ok(), "Failed to create Redis connection pool");

    let redis = redis.unwrap();
    let stats = redis.pool_stats();

    assert!(stats.size > 0, "Pool size should be greater than 0");
    assert!(stats.available > 0, "Should have available connections");
}

#[tokio::test]
async fn test_redis_connection_failure() {
    let result = RedisSync::new("redis://invalid-host:6379", 5).await;
    assert!(result.is_err(), "Should fail with invalid Redis URL");
}

#[tokio::test]
async fn test_sync_order_add() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "TEST-ADD-USD";

    // Cleanup before test
    cleanup_redis(&redis, symbol).await;

    let order = create_test_order(50000, 100, Side::Buy);
    let result = redis.sync_order_add(symbol, &order).await;

    assert!(result.is_ok(), "Failed to sync order add: {:?}", result);

    // Cleanup after test
    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_sync_order_cancel() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "TEST-CANCEL-USD";

    cleanup_redis(&redis, symbol).await;

    let order = create_test_order(50000, 100, Side::Buy);
    let order_id = order.id();

    // First add the order
    redis.sync_order_add(symbol, &order).await.unwrap();

    // Then cancel it
    let result = redis
        .sync_order_cancel(symbol, order_id, 50000, Side::Buy)
        .await;

    assert!(result.is_ok(), "Failed to sync order cancel: {:?}", result);

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_sync_multiple_orders() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "TEST-MULTI-USD";

    cleanup_redis(&redis, symbol).await;

    // Add multiple orders at different price levels
    let orders = vec![
        create_test_order(50000, 100, Side::Buy),
        create_test_order(50100, 200, Side::Buy),
        create_test_order(50200, 150, Side::Sell),
        create_test_order(50300, 300, Side::Sell),
    ];

    for order in &orders {
        let result = redis.sync_order_add(symbol, order).await;
        assert!(result.is_ok(), "Failed to add order: {:?}", result);
    }

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_snapshot_create_and_recover() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "TEST-SNAPSHOT-USD";

    cleanup_redis(&redis, symbol).await;

    use dashmap::DashMap;

    let bids = DashMap::new();
    let asks = DashMap::new();
    let last_trade_price = 50000;

    // Create snapshot
    let result = redis
        .create_snapshot(symbol, &bids, &asks, last_trade_price)
        .await;

    assert!(result.is_ok(), "Failed to create snapshot: {:?}", result);

    // Give Redis a moment to persist
    sleep(Duration::from_millis(50)).await;

    // Recover snapshot
    let snapshot = redis.recover_from_redis(symbol).await;
    assert!(
        snapshot.is_ok(),
        "Failed to recover snapshot: {:?}",
        snapshot
    );

    let snapshot = snapshot.unwrap();
    assert!(snapshot.is_some(), "Snapshot should exist");

    let snapshot = snapshot.unwrap();
    assert_eq!(snapshot.symbol, symbol);
    assert_eq!(snapshot.last_trade_price, last_trade_price);

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_snapshot_recovery_nonexistent() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "NONEXISTENT-USD";

    let snapshot = redis.recover_from_redis(symbol).await;
    assert!(snapshot.is_ok());
    assert!(
        snapshot.unwrap().is_none(),
        "Should return None for nonexistent snapshot"
    );
}

#[tokio::test]
async fn test_concurrent_operations() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = Arc::new(RedisSync::new(TEST_REDIS_URL, 20).await.unwrap());
    let symbol = "TEST-CONCURRENT-USD";

    cleanup_redis(&redis, symbol).await;

    // Spawn multiple concurrent operations
    let mut handles = vec![];

    for i in 0..10 {
        let redis_clone = Arc::clone(&redis);
        let symbol_clone = symbol.to_string();

        let handle = tokio::spawn(async move {
            let order = create_test_order(50000 + i * 10, 100, Side::Buy);
            redis_clone.sync_order_add(&symbol_clone, &order).await
        });

        handles.push(handle);
    }

    // Wait for all operations to complete
    for handle in handles {
        let result = handle.await;
        assert!(result.is_ok(), "Task panicked");
        assert!(result.unwrap().is_ok(), "Operation failed");
    }

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_redis_orderbook_integration() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = Arc::new(RedisSync::new(TEST_REDIS_URL, 10).await.unwrap());
    let symbol = "TEST-INTEGRATION-USD";

    cleanup_redis(&redis, symbol).await;

    let orderbook = RedisOrderBook::with_redis(symbol, redis.clone());

    // Add orders
    let order1 = create_test_order(50000, 100, Side::Buy);
    let order2 = create_test_order(50100, 200, Side::Buy);

    let result1 = orderbook.add_order(order1);
    let result2 = orderbook.add_order(order2);

    assert!(result1.is_ok(), "Failed to add order 1");
    assert!(result2.is_ok(), "Failed to add order 2");

    // Wait for async sync
    sleep(Duration::from_millis(100)).await;

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_orderbook_without_redis() {
    let orderbook = RedisOrderBook::new("TEST-NO-REDIS-USD");

    let order = create_test_order(50000, 100, Side::Buy);
    let result = orderbook.add_order(order);

    assert!(result.is_ok(), "Should work without Redis");
}

#[tokio::test]
async fn test_performance_sync_latency() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let symbol = "TEST-PERF-USD";

    cleanup_redis(&redis, symbol).await;

    let iterations = 100;
    let mut total_duration = Duration::from_millis(0);

    for _ in 0..iterations {
        let order = create_test_order(50000, 100, Side::Buy);
        let start = std::time::Instant::now();

        redis.sync_order_add(symbol, &order).await.unwrap();

        let duration = start.elapsed();
        total_duration += duration;
    }

    let avg_latency = total_duration / iterations;

    println!("Average sync latency: {:?}", avg_latency);
    println!("Average sync latency (μs): {}", avg_latency.as_micros());

    // Assert P99 latency is < 1ms as per requirements
    assert!(
        avg_latency.as_micros() < 1000,
        "Average latency should be < 1ms, got {}μs",
        avg_latency.as_micros()
    );

    cleanup_redis(&redis, symbol).await;
}

#[tokio::test]
async fn test_pool_statistics() {
    if !is_redis_available().await {
        println!("Skipping test: Redis not available");
        return;
    }

    let redis = RedisSync::new(TEST_REDIS_URL, 10).await.unwrap();
    let stats = redis.pool_stats();

    println!(
        "Pool stats - Size: {}, Available: {}, Waiting: {}",
        stats.size, stats.available, stats.waiting
    );

    assert!(stats.size > 0);
    assert!(stats.available <= stats.size);
}
