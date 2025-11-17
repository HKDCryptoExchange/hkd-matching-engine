//! Order book error types with enhanced context and categorization

use pricelevel::{OrderId, PriceLevelError, Side};
use std::fmt;

/// Errors that can occur within the OrderBook
#[derive(Debug)]
pub enum OrderBookError {
    /// Error from underlying price level operations
    PriceLevelError(PriceLevelError),

    /// Order not found in the book
    OrderNotFound {
        /// The order ID that was not found
        order_id: String,
        /// Optional context about where the lookup occurred
        context: Option<String>,
    },

    /// Invalid price level
    InvalidPriceLevel {
        /// The invalid price
        price: u64,
        /// Reason why it's invalid
        reason: String,
    },

    /// Price crossing (bid >= ask)
    PriceCrossing {
        /// Price that would cause crossing
        price: u64,
        /// Side of the order
        side: Side,
        /// Best opposite price
        opposite_price: u64,
    },

    /// Insufficient liquidity for market order
    InsufficientLiquidity {
        /// The side of the market order
        side: Side,
        /// Quantity requested
        requested: u64,
        /// Quantity available
        available: u64,
    },

    /// Operation not permitted for specified order type
    InvalidOperation {
        /// Description of the error
        message: String,
    },

    /// Concurrent modification detected
    ConcurrentModification {
        /// Order ID involved
        order_id: OrderId,
        /// Description of the conflict
        message: String,
    },

    /// Order book capacity exceeded
    CapacityExceeded {
        /// Current size
        current: usize,
        /// Maximum allowed
        max: usize,
        /// Type of capacity (orders, price_levels, etc.)
        capacity_type: String,
    },
}

/// Error severity for categorization and handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    /// Low severity - expected business logic rejections
    Low,
    /// Medium severity - unusual but recoverable conditions
    Medium,
    /// High severity - unexpected errors requiring attention
    High,
    /// Critical severity - system integrity issues
    Critical,
}

impl OrderBookError {
    /// Get the severity level of this error
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            // Expected business logic rejections
            OrderBookError::PriceCrossing { .. } => ErrorSeverity::Low,
            OrderBookError::InsufficientLiquidity { .. } => ErrorSeverity::Low,
            OrderBookError::OrderNotFound { .. } => ErrorSeverity::Low,

            // Unusual but recoverable
            OrderBookError::InvalidOperation { .. } => ErrorSeverity::Medium,
            OrderBookError::InvalidPriceLevel { .. } => ErrorSeverity::Medium,

            // Unexpected conditions
            OrderBookError::ConcurrentModification { .. } => ErrorSeverity::High,
            OrderBookError::CapacityExceeded { .. } => ErrorSeverity::High,
            OrderBookError::PriceLevelError(_) => ErrorSeverity::High,
        }
    }

    /// Check if this error is recoverable
    pub fn is_recoverable(&self) -> bool {
        matches!(self.severity(), ErrorSeverity::Low | ErrorSeverity::Medium)
    }

    /// Get error category for metrics
    pub fn category(&self) -> &'static str {
        match self {
            OrderBookError::PriceLevelError(_) => "price_level_error",
            OrderBookError::OrderNotFound { .. } => "order_not_found",
            OrderBookError::InvalidPriceLevel { .. } => "invalid_price",
            OrderBookError::PriceCrossing { .. } => "price_crossing",
            OrderBookError::InsufficientLiquidity { .. } => "insufficient_liquidity",
            OrderBookError::InvalidOperation { .. } => "invalid_operation",
            OrderBookError::ConcurrentModification { .. } => "concurrent_modification",
            OrderBookError::CapacityExceeded { .. } => "capacity_exceeded",
        }
    }

    /// Create an enhanced OrderNotFound error with context
    pub fn order_not_found(order_id: impl Into<String>, context: Option<String>) -> Self {
        OrderBookError::OrderNotFound {
            order_id: order_id.into(),
            context,
        }
    }

    /// Create an InvalidPriceLevel error with reason
    pub fn invalid_price(price: u64, reason: impl Into<String>) -> Self {
        OrderBookError::InvalidPriceLevel {
            price,
            reason: reason.into(),
        }
    }
}

impl fmt::Display for OrderBookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderBookError::PriceLevelError(err) => write!(f, "Price level error: {err}"),
            OrderBookError::OrderNotFound { order_id, context } => {
                if let Some(ctx) = context {
                    write!(f, "Order not found: {order_id} (context: {ctx})")
                } else {
                    write!(f, "Order not found: {order_id}")
                }
            },
            OrderBookError::InvalidPriceLevel { price, reason } => {
                write!(f, "Invalid price level: {price} - {reason}")
            },
            OrderBookError::PriceCrossing {
                price,
                side,
                opposite_price,
            } => {
                write!(
                    f,
                    "Price crossing: {side:?} {price} would cross opposite at {opposite_price}"
                )
            },
            OrderBookError::InsufficientLiquidity {
                side,
                requested,
                available,
            } => {
                write!(
                    f,
                    "Insufficient liquidity for {side:?} order: requested {requested}, available \
                     {available}"
                )
            },
            OrderBookError::InvalidOperation { message } => {
                write!(f, "Invalid operation: {message}")
            },
            OrderBookError::ConcurrentModification { order_id, message } => {
                write!(
                    f,
                    "Concurrent modification detected for order {order_id}: {message}"
                )
            },
            OrderBookError::CapacityExceeded {
                current,
                max,
                capacity_type,
            } => {
                write!(
                    f,
                    "Capacity exceeded for {capacity_type}: current {current}, max {max}"
                )
            },
        }
    }
}

impl std::error::Error for OrderBookError {}

impl From<PriceLevelError> for OrderBookError {
    fn from(err: PriceLevelError) -> Self {
        OrderBookError::PriceLevelError(err)
    }
}
