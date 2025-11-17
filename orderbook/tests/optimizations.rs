//! Unit tests for OrderBook optimizations
//!
//! Tests for:
//! - Memory pool optimization
//! - Smart cache invalidation
//! - Batch operations
//! - Enhanced error handling

#[cfg(test)]
mod tests {
    use crate::orderbook::{ErrorSeverity, MatchingPool, OrderBook, OrderBookError};
    use pricelevel::{OrderId, OrderType, Side, TimeInForce};

    fn setup_book() -> OrderBook {
        OrderBook::new("TEST_OPT")
    }

    fn create_limit_order(side: Side, price: u64, quantity: u64) -> OrderType<()> {
        OrderType::Standard {
            id: OrderId::new(),
            side,
            price,
            quantity,
            time_in_force: TimeInForce::Gtc,
            timestamp: crate::utils::current_time_millis(),
            extra_fields: (),
        }
    }

    // ==================== Memory Pool Tests ====================

    #[test]
    fn test_memory_pool_reuse() {
        let pool = MatchingPool::new();

        // Get a vector from pool
        let vec1 = pool.get_filled_orders_vec();
        assert_eq!(vec1.len(), 0);
        assert!(vec1.capacity() >= 64); // Should have optimized capacity

        // Return it
        pool.return_filled_orders_vec(vec1);

        // Get another one - should reuse the same vec
        let vec2 = pool.get_filled_orders_vec();
        assert_eq!(vec2.len(), 0);
        assert!(vec2.capacity() >= 64);

        pool.return_filled_orders_vec(vec2);
    }

    #[test]
    fn test_memory_pool_bounded_growth() {
        let pool = MatchingPool::new();

        // Add more than max pool size
        for _ in 0..20 {
            let vec = pool.get_filled_orders_vec();
            pool.return_filled_orders_vec(vec);
        }

        // Pool size should be bounded to POOL_MAX_SIZE (16)
        let stats = pool.stats();
        assert!(
            stats.filled_orders_pool_size <= 16,
            "Pool size should be bounded"
        );
    }

    #[test]
    fn test_price_vec_pool() {
        let pool = MatchingPool::new();

        let vec = pool.get_price_vec();
        assert!(vec.capacity() >= 128); // Optimized for price vectors

        pool.return_price_vec(vec);

        let stats = pool.stats();
        assert_eq!(stats.price_vec_pool_size, 1);
    }

    // ==================== Smart Cache Tests ====================

    #[test]
    fn test_cache_selective_invalidation() {
        let book = setup_book();

        // Add bid and ask orders
        let bid_order = create_limit_order(Side::Buy, 100, 10);
        book.add_order(bid_order).unwrap();

        let ask_order = create_limit_order(Side::Sell, 110, 10);
        book.add_order(ask_order).unwrap();

        // Cache should be populated
        let best_bid = book.best_bid();
        let best_ask = book.best_ask();
        assert_eq!(best_bid, Some(100));
        assert_eq!(best_ask, Some(110));

        // Now test selective invalidation by modifying only bid side
        let new_bid = create_limit_order(Side::Buy, 105, 5);
        book.add_order(new_bid).unwrap();

        // Best bid should update
        assert_eq!(book.best_bid(), Some(105));
        // Best ask should remain the same
        assert_eq!(book.best_ask(), Some(110));
    }

    #[test]
    fn test_cache_invalidate_if_best() {
        let book = setup_book();

        // Add orders at various price levels
        book.add_order(create_limit_order(Side::Buy, 100, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Buy, 95, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Buy, 90, 10))
            .unwrap();

        // Best bid should be 100
        assert_eq!(book.best_bid(), Some(100));

        // Cancel an order deep in the book (90) - should not affect best
        let order_at_90 = book.get_orders_at_price(90, Side::Buy)[0].id();
        book.cancel_order(order_at_90).unwrap();

        // Best bid should still be 100 (cache might still be valid)
        assert_eq!(book.best_bid(), Some(100));

        // Cancel the best bid - should invalidate cache
        let order_at_100 = book.get_orders_at_price(100, Side::Buy)[0].id();
        book.cancel_order(order_at_100).unwrap();

        // Best bid should now be 95
        assert_eq!(book.best_bid(), Some(95));
    }

    #[test]
    fn test_cache_spread_calculation() {
        let book = setup_book();

        book.add_order(create_limit_order(Side::Buy, 100, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Sell, 110, 10))
            .unwrap();

        let spread = book.spread();
        assert_eq!(spread, Some(10));

        let mid_price = book.mid_price();
        assert_eq!(mid_price, Some(105.0));
    }

    // ==================== Batch Operations Tests ====================

    #[test]
    fn test_batch_add_orders() {
        let book = setup_book();

        let orders = vec![
            create_limit_order(Side::Buy, 100, 10),
            create_limit_order(Side::Buy, 95, 10),
            create_limit_order(Side::Sell, 105, 10),
            create_limit_order(Side::Sell, 110, 10),
        ];

        let results = book.add_orders_batch(orders);

        assert_eq!(results.len(), 4);
        assert!(results.iter().all(|r| r.is_ok()));

        // Check book state
        assert_eq!(book.best_bid(), Some(100));
        assert_eq!(book.best_ask(), Some(105));
        assert_eq!(book.order_count(), 4);
    }

    #[test]
    fn test_batch_cancel_orders() {
        let book = setup_book();

        // Add some orders
        let id1 = create_limit_order(Side::Buy, 100, 10);
        let order_id1 = id1.id();
        book.add_order(id1).unwrap();

        let id2 = create_limit_order(Side::Buy, 95, 10);
        let order_id2 = id2.id();
        book.add_order(id2).unwrap();

        let id3 = create_limit_order(Side::Sell, 105, 10);
        let order_id3 = id3.id();
        book.add_order(id3).unwrap();

        assert_eq!(book.order_count(), 3);

        // Batch cancel
        let results = book.cancel_orders_batch(&[order_id1, order_id2, order_id3]);

        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| r.is_ok()));
        assert_eq!(book.order_count(), 0);
    }

    #[test]
    fn test_batch_operations_partial_success() {
        let book = setup_book();

        let id1 = create_limit_order(Side::Buy, 100, 10);
        let order_id1 = id1.id();
        book.add_order(id1).unwrap();

        // Try to cancel: one valid, one invalid
        let fake_id = OrderId::new();
        let results = book.cancel_orders_batch(&[order_id1, fake_id]);

        assert_eq!(results.len(), 2);
        assert!(results[0].is_ok());
        assert!(results[0].as_ref().unwrap().is_some());
        assert!(results[1].is_ok());
        assert!(results[1].as_ref().unwrap().is_none()); // Not found
    }

    #[test]
    fn test_book_depth() {
        let book = setup_book();

        assert_eq!(book.depth(), (0, 0));

        book.add_order(create_limit_order(Side::Buy, 100, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Buy, 95, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Sell, 105, 10))
            .unwrap();

        assert_eq!(book.depth(), (2, 1)); // 2 bid levels, 1 ask level
    }

    #[test]
    fn test_book_clear() {
        let book = setup_book();

        book.add_order(create_limit_order(Side::Buy, 100, 10))
            .unwrap();
        book.add_order(create_limit_order(Side::Sell, 105, 10))
            .unwrap();

        assert_eq!(book.order_count(), 2);

        book.clear();

        assert_eq!(book.order_count(), 0);
        assert_eq!(book.depth(), (0, 0));
        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
    }

    // ==================== Enhanced Error Handling Tests ====================

    #[test]
    fn test_error_severity_classification() {
        // Low severity - expected business logic
        let price_crossing = OrderBookError::PriceCrossing {
            price: 100,
            side: Side::Buy,
            opposite_price: 95,
        };
        assert_eq!(price_crossing.severity(), ErrorSeverity::Low);
        assert!(price_crossing.is_recoverable());

        // Medium severity - unusual but recoverable
        let invalid_op = OrderBookError::InvalidOperation {
            message: "test".to_string(),
        };
        assert_eq!(invalid_op.severity(), ErrorSeverity::Medium);
        assert!(invalid_op.is_recoverable());

        // High severity - unexpected
        let concurrent = OrderBookError::ConcurrentModification {
            order_id: OrderId::new(),
            message: "test".to_string(),
        };
        assert_eq!(concurrent.severity(), ErrorSeverity::High);
        assert!(!concurrent.is_recoverable());

        let capacity = OrderBookError::CapacityExceeded {
            current: 1000,
            max: 500,
            capacity_type: "orders".to_string(),
        };
        assert_eq!(capacity.severity(), ErrorSeverity::High);
        assert!(!capacity.is_recoverable());
    }

    #[test]
    fn test_error_categories() {
        let errors = vec![
            OrderBookError::PriceCrossing {
                price: 100,
                side: Side::Buy,
                opposite_price: 95,
            },
            OrderBookError::InsufficientLiquidity {
                side: Side::Buy,
                requested: 100,
                available: 50,
            },
            OrderBookError::order_not_found("test_id", None),
            OrderBookError::invalid_price(100, "too low"),
            OrderBookError::InvalidOperation {
                message: "test".to_string(),
            },
            OrderBookError::ConcurrentModification {
                order_id: OrderId::new(),
                message: "test".to_string(),
            },
            OrderBookError::CapacityExceeded {
                current: 100,
                max: 50,
                capacity_type: "test".to_string(),
            },
        ];

        let categories: Vec<&str> = errors.iter().map(|e| e.category()).collect();

        assert_eq!(categories[0], "price_crossing");
        assert_eq!(categories[1], "insufficient_liquidity");
        assert_eq!(categories[2], "order_not_found");
        assert_eq!(categories[3], "invalid_price");
        assert_eq!(categories[4], "invalid_operation");
        assert_eq!(categories[5], "concurrent_modification");
        assert_eq!(categories[6], "capacity_exceeded");
    }

    #[test]
    fn test_enhanced_error_context() {
        let err1 = OrderBookError::order_not_found("order_123", Some("during cancel".to_string()));
        assert!(err1.to_string().contains("order_123"));
        assert!(err1.to_string().contains("during cancel"));

        let err2 = OrderBookError::order_not_found("order_456", None);
        assert!(err2.to_string().contains("order_456"));
        assert!(!err2.to_string().contains("context"));

        let err3 = OrderBookError::invalid_price(100, "below minimum");
        assert!(err3.to_string().contains("100"));
        assert!(err3.to_string().contains("below minimum"));
    }

    #[test]
    fn test_error_display_formatting() {
        let err = OrderBookError::ConcurrentModification {
            order_id: OrderId::from_u64(12345),
            message: "order was modified by another thread".to_string(),
        };
        let display = format!("{}", err);
        assert!(display.contains("Concurrent modification"));
        assert!(display.contains("12345"));
        assert!(display.contains("modified by another thread"));

        let err2 = OrderBookError::CapacityExceeded {
            current: 1500,
            max: 1000,
            capacity_type: "price_levels".to_string(),
        };
        let display2 = format!("{}", err2);
        assert!(display2.contains("Capacity exceeded"));
        assert!(display2.contains("price_levels"));
        assert!(display2.contains("1500"));
        assert!(display2.contains("1000"));
    }

    // ==================== Integration Tests ====================

    #[test]
    fn test_high_frequency_operations_with_cache() {
        let book = setup_book();

        // Simulate high-frequency trading scenario
        for i in 0..100 {
            let price = 1000 + i;
            book.add_order(create_limit_order(Side::Buy, price, 10))
                .unwrap();
        }

        for i in 0..100 {
            let price = 1100 + i;
            book.add_order(create_limit_order(Side::Sell, price, 10))
                .unwrap();
        }

        // Best bid should be 1099 (highest buy)
        assert_eq!(book.best_bid(), Some(1099));
        // Best ask should be 1100 (lowest sell)
        assert_eq!(book.best_ask(), Some(1100));

        // Cancel some middle orders - cache should handle efficiently
        let orders_at_1050 = book.get_orders_at_price(1050, Side::Buy);
        if !orders_at_1050.is_empty() {
            book.cancel_order(orders_at_1050[0].id()).unwrap();
        }

        // Best prices should remain unchanged
        assert_eq!(book.best_bid(), Some(1099));
        assert_eq!(book.best_ask(), Some(1100));
    }

    #[test]
    fn test_matching_with_memory_pool() {
        let book = setup_book();

        // Add multiple sell orders at different prices
        for i in 0..10 {
            let price = 100 + i * 5;
            book.add_order(create_limit_order(Side::Sell, price, 10))
                .unwrap();
        }

        // Large market buy that will match multiple levels
        let buy_id = OrderId::new();
        let result = book.match_market_order(buy_id, 50, Side::Buy);

        assert!(result.is_ok());
        let match_result = result.unwrap();
        assert_eq!(match_result.remaining_quantity, 0);
        assert!(match_result.transactions.as_vec().len() > 0);

        // Memory pool should have been used internally
        // (we can't directly test this, but the operation should complete successfully)
    }
}
