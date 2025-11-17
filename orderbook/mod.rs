//! OrderBook implementation for managing multiple price levels and order matching.

pub mod batch_processor;
pub mod book;
pub mod error;
pub mod matching;
pub mod metrics_collector;
pub mod performance_monitor;
pub mod rayon_batch_processor;
pub mod redis_integration;
pub mod validator;

mod cache;
/// Contains the core logic for modifying the order book state, such as adding, canceling, or updating orders.
pub mod modifications;
pub mod operations;
mod pool;
mod private;
pub mod snapshot;
pub mod simd_helpers;
mod tests;

pub use batch_processor::{BatchConfig, BatchError, BatchProcessor, BatchResult, BatchStats};
pub use book::OrderBook;
pub use error::{ErrorSeverity, OrderBookError};
pub use metrics_collector::{
    BatchMetrics, OptimizationMetricsCollector, PoolMetrics, SimdMetrics,
};
pub use performance_monitor::{
    ErrorRateStats, LatencyStats, PerformanceMonitor, PerformanceReport, TpsStats,
};
pub use pool::{MatchingPool, PoolStats};
pub use rayon_batch_processor::{RayonBatchConfig, RayonBatchError, RayonBatchProcessor, RayonBatchResult};
pub use redis_integration::{OrderBookRedisExt, RedisOrderBook};
pub use snapshot::OrderBookSnapshot;
pub use validator::{OrderValidator, SymbolConfig, ValidationError};
