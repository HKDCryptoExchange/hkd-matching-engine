//! Redis integration module for OrderBook
//!
//! Provides hooks to synchronize orderbook operations with Redis

use crate::orderbook::book::OrderBook;
use crate::orderbook::error::OrderBookError;
use crate::storage::redis_sync::RedisSync;
use pricelevel::{MatchResult, OrderId, OrderType, Side};

// Type alias for our OrderType with OrderId
type Order = OrderType<()>;
use std::sync::Arc;
use tracing::{debug, error};

/// Extension trait to add Redis sync capabilities to OrderBook
pub trait OrderBookRedisExt {
    /// Add an order with Redis synchronization
    fn add_order_with_redis(
        &self,
        order: Order,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<Arc<Order>, OrderBookError>;

    /// Cancel an order with Redis synchronization
    fn cancel_order_with_redis(
        &self,
        order_id: OrderId,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<Option<Arc<Order>>, OrderBookError>;

    /// Match order with Redis synchronization
    fn match_order_with_redis(
        &self,
        order_id: OrderId,
        side: Side,
        quantity: u64,
        limit_price: Option<u64>,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<MatchResult, OrderBookError>;
}

impl OrderBookRedisExt for OrderBook {
    fn add_order_with_redis(
        &self,
        order: Order,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<Arc<Order>, OrderBookError> {
        // First, add the order to the orderbook (memory operation)
        let result = self.add_order(order.clone());

        // If successful and Redis is available, sync asynchronously
        if result.is_ok() {
            if let Some(redis_sync) = redis {
                let symbol = self.symbol().to_string();
                let order_clone = order.clone();
                let redis_clone = Arc::clone(redis_sync);

                // Spawn async task to avoid blocking orderbook operations
                tokio::spawn(async move {
                    match redis_clone.sync_order_add(&symbol, &order_clone).await {
                        Ok(_) => {
                            debug!("Successfully synced order add to Redis for {}", symbol);
                        },
                        Err(e) => {
                            error!("Failed to sync order add to Redis for {}: {}", symbol, e);
                            // TODO: Add alerting mechanism here
                        },
                    }
                });
            }
        }

        result
    }

    fn cancel_order_with_redis(
        &self,
        order_id: OrderId,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<Option<Arc<Order>>, OrderBookError> {
        // Store price and side before canceling (we need this for Redis sync)
        let location = self
            .order_locations
            .get(&order_id)
            .map(|val| (*val.key(), *val.value()));

        // Cancel the order in memory
        let result = self.cancel_order(order_id);

        // If successful and Redis is available, sync asynchronously
        if let (Ok(Some(_)), Some((_, (price, side)))) = (&result, location) {
            if let Some(redis_sync) = redis {
                let symbol = self.symbol().to_string();
                let redis_clone = Arc::clone(redis_sync);

                tokio::spawn(async move {
                    match redis_clone
                        .sync_order_cancel(&symbol, order_id, price, side)
                        .await
                    {
                        Ok(_) => {
                            debug!("Successfully synced order cancel to Redis for {}", symbol);
                        },
                        Err(e) => {
                            error!("Failed to sync order cancel to Redis for {}: {}", symbol, e);
                            // TODO: Add alerting mechanism here
                        },
                    }
                });
            }
        }

        result
    }

    fn match_order_with_redis(
        &self,
        order_id: OrderId,
        side: Side,
        quantity: u64,
        limit_price: Option<u64>,
        redis: Option<&Arc<RedisSync>>,
    ) -> Result<MatchResult, OrderBookError> {
        // Perform matching in memory
        let result = self.match_order(order_id, side, quantity, limit_price);

        // If successful and Redis is available, sync asynchronously
        if let Ok(ref match_result) = result {
            if !match_result.filled_order_ids.is_empty() {
                if let Some(redis_sync) = redis {
                    let symbol = self.symbol().to_string();
                    let match_result_clone = match_result.clone();
                    let redis_clone = Arc::clone(redis_sync);

                    tokio::spawn(async move {
                        match redis_clone
                            .sync_order_match(&symbol, &match_result_clone)
                            .await
                        {
                            Ok(_) => {
                                debug!("Successfully synced match result to Redis for {}", symbol);
                            },
                            Err(e) => {
                                error!(
                                    "Failed to sync match result to Redis for {}: {}",
                                    symbol, e
                                );
                                // TODO: Add alerting mechanism here
                            },
                        }
                    });
                }
            }
        }

        result
    }
}

/// OrderBook wrapper with built-in Redis synchronization
pub struct RedisOrderBook {
    /// The underlying orderbook
    orderbook: OrderBook,
    /// Redis sync instance (optional)
    redis_sync: Option<Arc<RedisSync>>,
}

impl RedisOrderBook {
    /// Create a new RedisOrderBook without Redis sync
    pub fn new(symbol: &str) -> Self {
        Self {
            orderbook: OrderBook::new(symbol),
            redis_sync: None,
        }
    }

    /// Create a new RedisOrderBook with Redis sync enabled
    pub fn with_redis(symbol: &str, redis_sync: Arc<RedisSync>) -> Self {
        Self {
            orderbook: OrderBook::new(symbol),
            redis_sync: Some(redis_sync),
        }
    }

    /// Add an order (automatically syncs to Redis if configured)
    pub fn add_order(&self, order: Order) -> Result<Arc<Order>, OrderBookError> {
        self.orderbook
            .add_order_with_redis(order, self.redis_sync.as_ref())
    }

    /// Cancel an order (automatically syncs to Redis if configured)
    pub fn cancel_order(&self, order_id: OrderId) -> Result<Option<Arc<Order>>, OrderBookError> {
        self.orderbook
            .cancel_order_with_redis(order_id, self.redis_sync.as_ref())
    }

    /// Match an order (automatically syncs to Redis if configured)
    pub fn match_order(
        &self,
        order_id: OrderId,
        side: Side,
        quantity: u64,
        limit_price: Option<u64>,
    ) -> Result<MatchResult, OrderBookError> {
        self.orderbook.match_order_with_redis(
            order_id,
            side,
            quantity,
            limit_price,
            self.redis_sync.as_ref(),
        )
    }

    /// Get reference to underlying orderbook
    pub fn orderbook(&self) -> &OrderBook {
        &self.orderbook
    }

    /// Get reference to Redis sync (if configured)
    pub fn redis_sync(&self) -> Option<&Arc<RedisSync>> {
        self.redis_sync.as_ref()
    }

    /// Start background snapshot task (if Redis is configured)
    pub fn start_snapshot_task(&self) -> Option<tokio::task::JoinHandle<()>> {
        if let Some(redis_sync) = &self.redis_sync {
            let symbol = self.orderbook.symbol().to_string();
            let bids = Arc::new(self.orderbook.bids.clone());
            let asks = Arc::new(self.orderbook.asks.clone());
            let last_trade_price = Arc::new(std::sync::atomic::AtomicU64::new(
                self.orderbook.last_trade_price().unwrap_or(0),
            ));

            Some(RedisSync::start_snapshot_task(
                Arc::clone(redis_sync),
                symbol,
                bids,
                asks,
                last_trade_price,
            ))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::redis_sync::RedisSync;
    use pricelevel::{OrderType, Side};

    #[tokio::test]
    async fn test_orderbook_without_redis() {
        let orderbook = RedisOrderBook::new("BTC-USD");

        let order = OrderType::Standard {
            id: OrderId::new(),
            price: 50000,
            quantity: 100,
            side: Side::Buy,
            timestamp: chrono::Utc::now().timestamp_millis() as u64,
            time_in_force: pricelevel::TimeInForce::Gtc,
            extra_fields: (),
        };

        let result = orderbook.add_order(order);
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_orderbook_with_redis() {
        // Skip if Redis is not available
        if let Ok(redis_sync) = RedisSync::new("redis://127.0.0.1:6379", 10).await {
            let orderbook = RedisOrderBook::with_redis("BTC-USD", Arc::new(redis_sync));

            let order = OrderType::Standard {
                id: OrderId::new(),
                price: 50000,
                quantity: 100,
                side: Side::Buy,
                timestamp: chrono::Utc::now().timestamp_millis() as u64,
                time_in_force: pricelevel::TimeInForce::Gtc,
                extra_fields: (),
            };

            let result = orderbook.add_order(order);
            assert!(result.is_ok());

            // Wait a bit for async sync to complete
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }
}
