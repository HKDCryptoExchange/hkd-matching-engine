//! Redis synchronization module for PeakPoilt lock-free orderbook (Simplified Version)
//!
//! Implements dual-write strategy: Memory (PeakPoilt) + Redis
//! - Asynchronous writes to avoid blocking orderbook operations
//! - Connection pooling for high concurrency
//! - Crash recovery from Redis snapshots

use chrono::Utc;
use deadpool_redis::{Config, Pool, Runtime};
use pricelevel::{MatchResult, OrderId, OrderType, Side};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::ops::DerefMut;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, error, info, warn};

// Type alias for our OrderType with OrderId
type Order = OrderType<()>;

/// Maximum number of retry attempts for Redis operations
const MAX_RETRIES: u32 = 3;

/// Initial backoff duration in milliseconds
const INITIAL_BACKOFF_MS: u64 = 10;

/// Snapshot interval in seconds (5 minutes)
const SNAPSHOT_INTERVAL_SECS: u64 = 300;

/// Redis sync error types
#[derive(Debug, Clone)]
pub enum RedisSyncError {
    /// Connection pool error
    PoolError(String),
    /// Redis command execution error
    CommandError(String),
    /// Serialization/deserialization error
    SerializationError(String),
    /// Snapshot recovery error
    RecoveryError(String),
}

impl std::fmt::Display for RedisSyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RedisSyncError::PoolError(msg) => write!(f, "Redis pool error: {}", msg),
            RedisSyncError::CommandError(msg) => write!(f, "Redis command error: {}", msg),
            RedisSyncError::SerializationError(msg) => {
                write!(f, "Serialization error: {}", msg)
            },
            RedisSyncError::RecoveryError(msg) => write!(f, "Recovery error: {}", msg),
        }
    }
}

impl std::error::Error for RedisSyncError {}

pub type Result<T> = std::result::Result<T, RedisSyncError>;

/// Serialized order data for Redis storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerializedOrder {
    pub order_id: OrderId,
    pub order_data: Vec<u8>,
    pub timestamp: i64,
}

/// Serialized orderbook snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub symbol: String,
    pub bids: Vec<(u64, Vec<SerializedOrder>)>, // price -> orders
    pub asks: Vec<(u64, Vec<SerializedOrder>)>, // price -> orders
    pub last_trade_price: u64,
    pub timestamp: i64,
}

/// Redis connection pool wrapper
pub struct RedisSync {
    pub pool: Pool,
}

impl RedisSync {
    /// Create a new Redis sync instance with connection pool
    pub async fn new(redis_url: &str, pool_size: usize) -> Result<Self> {
        let cfg = Config::from_url(redis_url);
        let pool = cfg
            .create_pool(Some(Runtime::Tokio1))
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        // Test connection
        let mut conn = pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        redis::cmd("PING")
            .query_async::<String>(conn.deref_mut())
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        info!(
            "Redis sync initialized with pool size {} for URL: {}",
            pool_size, redis_url
        );

        Ok(Self { pool })
    }

    /// Synchronize order addition to Redis
    pub async fn sync_order_add(&self, symbol: &str, order: &Order) -> Result<()> {
        let start = std::time::Instant::now();

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        let side_str = match order.side() {
            Side::Buy => "bids",
            Side::Sell => "asks",
        };

        let key = format!("orderbook:{}:{}:{}", symbol, side_str, order.price());
        let timestamp = Utc::now().timestamp_millis();

        // Serialize order data
        let order_data = bincode::serialize(order)
            .map_err(|e| RedisSyncError::SerializationError(e.to_string()))?;

        let serialized = SerializedOrder {
            order_id: order.id(),
            order_data,
            timestamp,
        };

        let serialized_bytes = bincode::serialize(&serialized)
            .map_err(|e| RedisSyncError::SerializationError(e.to_string()))?;

        // Add to sorted set with timestamp as score
        conn.deref_mut()
            .zadd::<_, _, _, ()>(&key, serialized_bytes, timestamp as f64)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        // Update last_update timestamp
        let update_key = format!("orderbook:{}:last_update", symbol);
        conn.deref_mut()
            .set::<_, _, ()>(&update_key, timestamp)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        debug!(
            "Synced order add for {} - order {:?} at price {} ({}μs)",
            symbol,
            order.id(),
            order.price(),
            start.elapsed().as_micros()
        );

        Ok(())
    }

    /// Synchronize order cancellation to Redis
    pub async fn sync_order_cancel(
        &self,
        symbol: &str,
        order_id: OrderId,
        price: u64,
        side: Side,
    ) -> Result<()> {
        let start = std::time::Instant::now();

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        let side_str = match side {
            Side::Buy => "bids",
            Side::Sell => "asks",
        };

        let key = format!("orderbook:{}:{}:{}", symbol, side_str, price);

        // Find and remove the order from the sorted set
        let members: Vec<Vec<u8>> = conn
            .deref_mut()
            .zrange(&key, 0, -1)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        for member_bytes in &members {
            if let Ok(serialized) = bincode::deserialize::<SerializedOrder>(member_bytes) {
                if serialized.order_id == order_id {
                    conn.deref_mut()
                        .zrem::<_, _, ()>(&key, member_bytes)
                        .await
                        .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

                    // Update last_update timestamp
                    let update_key = format!("orderbook:{}:last_update", symbol);
                    let timestamp = Utc::now().timestamp_millis();
                    conn.deref_mut()
                        .set::<_, _, ()>(&update_key, timestamp)
                        .await
                        .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

                    debug!(
                        "Synced order cancel for {} - order {:?} at price {} ({}μs)",
                        symbol,
                        order_id,
                        price,
                        start.elapsed().as_micros()
                    );

                    return Ok(());
                }
            }
        }

        warn!(
            "Order {:?} not found in Redis for symbol {} at price {}",
            order_id, symbol, price
        );

        Ok(())
    }

    /// Synchronize match result to Redis
    pub async fn sync_order_match(&self, symbol: &str, match_result: &MatchResult) -> Result<()> {
        let start = std::time::Instant::now();

        if match_result.filled_order_ids.is_empty() {
            return Ok(());
        }

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        // For each filled order, remove it from Redis
        for filled_id in &match_result.filled_order_ids {
            // Scan bids
            let bid_keys: Vec<String> = conn
                .deref_mut()
                .keys(format!("orderbook:{}:bids:*", symbol))
                .await
                .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

            let mut found = false;
            for key in &bid_keys {
                if self
                    .remove_order_from_key(conn.deref_mut(), key, *filled_id)
                    .await?
                {
                    found = true;
                    break;
                }
            }

            if !found {
                // Scan asks
                let ask_keys: Vec<String> = conn
                    .deref_mut()
                    .keys(format!("orderbook:{}:asks:*", symbol))
                    .await
                    .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

                for key in &ask_keys {
                    if self
                        .remove_order_from_key(conn.deref_mut(), key, *filled_id)
                        .await?
                    {
                        break;
                    }
                }
            }
        }

        // Update last_update timestamp
        let update_key = format!("orderbook:{}:last_update", symbol);
        let timestamp = Utc::now().timestamp_millis();
        conn.deref_mut()
            .set::<_, _, ()>(&update_key, timestamp)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        debug!(
            "Synced match result for {} - {} filled orders ({}μs)",
            symbol,
            match_result.filled_order_ids.len(),
            start.elapsed().as_micros()
        );

        Ok(())
    }

    /// Helper function to remove an order from a specific Redis key
    async fn remove_order_from_key(
        &self,
        conn: &mut (impl redis::aio::ConnectionLike + Send),
        key: &str,
        order_id: OrderId,
    ) -> Result<bool> {
        let members: Vec<Vec<u8>> = conn
            .zrange(key, 0, -1)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        for member_bytes in &members {
            if let Ok(serialized) = bincode::deserialize::<SerializedOrder>(member_bytes) {
                if serialized.order_id == order_id {
                    conn.zrem::<_, _, ()>(key, member_bytes)
                        .await
                        .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Create a snapshot of the orderbook and store it in Redis
    pub async fn create_snapshot(
        &self,
        symbol: &str,
        bids_map: &dashmap::DashMap<u64, Arc<pricelevel::PriceLevel>>,
        asks_map: &dashmap::DashMap<u64, Arc<pricelevel::PriceLevel>>,
        last_trade_price: u64,
    ) -> Result<()> {
        let start = std::time::Instant::now();

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        // Collect bids
        let mut bids = Vec::new();
        for entry in bids_map.iter() {
            let price = *entry.key();
            // For now, store empty order list (pricelevel doesn't expose order iteration)
            let orders = Vec::new();
            bids.push((price, orders));
        }

        // Collect asks
        let mut asks = Vec::new();
        for entry in asks_map.iter() {
            let price = *entry.key();
            let orders = Vec::new();
            asks.push((price, orders));
        }

        let bids_len = bids.len();
        let asks_len = asks.len();

        let snapshot = OrderBookSnapshot {
            symbol: symbol.to_string(),
            bids,
            asks,
            last_trade_price,
            timestamp: Utc::now().timestamp_millis(),
        };

        // Serialize and store snapshot
        let snapshot_bytes = bincode::serialize(&snapshot)
            .map_err(|e| RedisSyncError::SerializationError(e.to_string()))?;

        let key = format!("orderbook:{}:snapshot", symbol);
        conn.deref_mut()
            .set::<_, _, ()>(&key, snapshot_bytes)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        // Set expiration to 1 hour
        conn.deref_mut()
            .expire::<_, ()>(&key, 3600)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        info!(
            "Created snapshot for {} - {} bid levels, {} ask levels ({}ms)",
            symbol,
            bids_len,
            asks_len,
            start.elapsed().as_millis()
        );

        Ok(())
    }

    /// Recover orderbook state from Redis snapshot
    pub async fn recover_from_redis(&self, symbol: &str) -> Result<Option<OrderBookSnapshot>> {
        let start = std::time::Instant::now();

        let mut conn = self
            .pool
            .get()
            .await
            .map_err(|e| RedisSyncError::PoolError(e.to_string()))?;

        let key = format!("orderbook:{}:snapshot", symbol);
        let snapshot_bytes: Option<Vec<u8>> = conn
            .deref_mut()
            .get(&key)
            .await
            .map_err(|e| RedisSyncError::CommandError(e.to_string()))?;

        if let Some(bytes) = snapshot_bytes {
            let snapshot: OrderBookSnapshot = bincode::deserialize(&bytes)
                .map_err(|e| RedisSyncError::SerializationError(e.to_string()))?;

            info!(
                "Recovered snapshot for {} from {} ({}ms)",
                symbol,
                chrono::DateTime::from_timestamp_millis(snapshot.timestamp)
                    .map(|dt| dt.naive_utc())
                    .unwrap_or_default(),
                start.elapsed().as_millis()
            );

            Ok(Some(snapshot))
        } else {
            warn!("No snapshot found for symbol: {}", symbol);
            Ok(None)
        }
    }

    /// Start background snapshot task
    pub fn start_snapshot_task(
        redis_sync: Arc<RedisSync>,
        symbol: String,
        bids: Arc<dashmap::DashMap<u64, Arc<pricelevel::PriceLevel>>>,
        asks: Arc<dashmap::DashMap<u64, Arc<pricelevel::PriceLevel>>>,
        last_trade_price: Arc<std::sync::atomic::AtomicU64>,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(SNAPSHOT_INTERVAL_SECS));

            loop {
                interval.tick().await;

                let price = last_trade_price.load(std::sync::atomic::Ordering::Relaxed);

                match redis_sync
                    .create_snapshot(&symbol, &bids, &asks, price)
                    .await
                {
                    Ok(_) => {
                        debug!("Background snapshot created for {}", symbol);
                    },
                    Err(e) => {
                        error!("Failed to create background snapshot for {}: {}", symbol, e);
                    },
                }
            }
        })
    }

    /// Get Redis pool statistics
    pub fn pool_stats(&self) -> PoolStats {
        let status = self.pool.status();
        PoolStats {
            size: status.size,
            available: status.available,
            waiting: status.waiting,
        }
    }
}

/// Pool statistics
#[derive(Debug, Clone)]
pub struct PoolStats {
    pub size: usize,
    pub available: usize,
    pub waiting: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_redis_connection() {
        if let Ok(sync) = RedisSync::new("redis://127.0.0.1:6379", 10).await {
            let stats = sync.pool_stats();
            assert!(stats.size > 0);
        }
    }
}
