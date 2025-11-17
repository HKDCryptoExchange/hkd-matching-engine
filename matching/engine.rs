///! Matching Engine - Manages multiple OrderBooks for different markets
///!
///! This module provides a high-level interface to manage trading across multiple markets.
///! Each market has its own OrderBook instance stored in a concurrent DashMap.

use crate::dto::{CreateOrderRequest, CreateOrderResponse, CancelOrderResponse, OrderBookResponse, PriceLevel, TradeRecord, TradeHistoryResponse, TradeHistoryQuery};
use crate::orderbook::{OrderBook, OrderBookError};
use dashmap::DashMap;
use pricelevel::{OrderId, Side, TimeInForce};
use std::sync::Arc;
use std::collections::VecDeque;
use tracing::{info, warn, debug};
use uuid::Uuid;

/// The main Matching Engine that manages multiple order books
pub struct MatchingEngine {
    /// Map of market_id to OrderBook instance
    /// Uses DashMap for concurrent access without locks
    markets: DashMap<u64, Arc<OrderBook>>,

    /// Map of market_id to trade history (last 1000 trades per market)
    /// Uses VecDeque for efficient push_front/pop_back operations
    trade_history: DashMap<u64, VecDeque<TradeRecord>>,

    /// Maximum number of trades to keep per market
    max_trades_per_market: usize,
}

impl MatchingEngine {
    /// Create a new MatchingEngine with predefined markets
    pub fn new() -> Self {
        let engine = Self {
            markets: DashMap::new(),
            trade_history: DashMap::new(),
            max_trades_per_market: 1000,
        };

        // Initialize default markets
        engine.create_market(1, "BTCUSDT");
        engine.create_market(2, "ETHUSDT");
        engine.create_market(3, "SOLUSDT");

        info!("MatchingEngine initialized with 3 markets");

        engine
    }

    /// Create a new market with the given ID and symbol
    pub fn create_market(&self, market_id: u64, symbol: &str) {
        let orderbook = Arc::new(OrderBook::new(symbol));
        self.markets.insert(market_id, orderbook);
        info!("Created market: {} (ID: {})", symbol, market_id);
    }

    /// Get an OrderBook by market ID
    fn get_market(&self, market_id: u64) -> Result<Arc<OrderBook>, MatchingEngineError> {
        self.markets
            .get(&market_id)
            .map(|entry| Arc::clone(entry.value()))
            .ok_or(MatchingEngineError::MarketNotFound(market_id))
    }

    /// Create a new order
    pub fn create_order(&self, req: &CreateOrderRequest) -> Result<CreateOrderResponse, MatchingEngineError> {
        debug!(
            "Creating order: market={}, side={}, price={}, size={}",
            req.market_id, req.side, req.price, req.size
        );

        // Get the market's order book
        let orderbook = self.get_market(req.market_id)?;

        // Parse price and size
        let price = Self::parse_price(&req.price)?;
        let size = Self::parse_size(&req.size)?;

        // Convert side
        let side = match req.side.as_str() {
            "buy" => Side::Buy,
            "sell" => Side::Sell,
            _ => return Err(MatchingEngineError::InvalidSide(req.side.clone())),
        };

        // Generate order ID (using OrderId's auto-generation)
        let order_id_pricelevel = OrderId::new();

        // Phase 2.2: Implement matching logic
        // Step 1: Try to match the order against existing orders
        let match_result = orderbook.match_order(
            order_id_pricelevel,
            side,
            size,
            Some(price),  // Limit price for limit orders
        )?;

        info!(
            "Order matching result: id={}, filled={}/{}, transactions={}",
            order_id_pricelevel,
            size - match_result.remaining_quantity,
            size,
            match_result.transactions.as_vec().len()
        );

        // Step 2: If there's remaining quantity, add it to the orderbook
        if match_result.remaining_quantity > 0 {
            orderbook.add_limit_order(
                order_id_pricelevel,
                price,
                match_result.remaining_quantity,  // Only add the remaining quantity
                side,
                TimeInForce::Gtc,
            )?;

            info!(
                "Order partially filled: id={}, remaining={}, added to book",
                order_id_pricelevel, match_result.remaining_quantity
            );
        }

        // Step 3: Determine order status
        let filled_quantity = size - match_result.remaining_quantity;
        let status = if match_result.is_complete {
            "filled"
        } else if filled_quantity > 0 {
            "partial"
        } else {
            "accepted"
        };

        let filled_size = Self::format_size(filled_quantity);
        let remaining_size = Self::format_size(match_result.remaining_quantity);

        // Step 4: Generate matches array from transactions
        let mut matches = Vec::new();
        let mut total_value: f64 = 0.0;

        for transaction in match_result.transactions.as_vec() {
            let match_price = Self::format_price(transaction.price);
            let match_size = Self::format_size(transaction.quantity);

            matches.push(crate::dto::MatchInfo {
                match_id: transaction.transaction_id.to_string(),
                price: match_price.clone(),
                size: match_size.clone(),
                maker_order_id: transaction.maker_order_id.to_string(),
                timestamp: transaction.timestamp,
            });

            // Calculate total value for average price
            total_value += (transaction.price as f64 / 100_000_000.0) * (transaction.quantity as f64 / 100_000_000.0);
        }

        // Step 5: Calculate average fill price
        let average_price = if filled_quantity > 0 && !matches.is_empty() {
            let average = total_value / (filled_quantity as f64 / 100_000_000.0);
            Some(format!("{:.2}", average))
        } else {
            None
        };

        info!(
            "Order completed: id={}, status={}, filled={}, avg_price={:?}, matches={}",
            order_id_pricelevel,
            status,
            filled_size,
            average_price,
            matches.len()
        );

        Ok(CreateOrderResponse {
            order_id: order_id_pricelevel.to_string(),
            status: status.to_string(),
            filled_size: filled_size.to_string(),
            remaining_size,
            average_price,
            matches,
        })
    }

    /// Cancel an existing order
    pub fn cancel_order(&self, market_id: u64, order_id_str: &str) -> Result<CancelOrderResponse, MatchingEngineError> {
        debug!("Cancelling order: market={}, order_id={}", market_id, order_id_str);

        // Get the market's order book
        let orderbook = self.get_market(market_id)?;

        // Parse order ID from string (uses OrderId's FromStr implementation)
        let order_id_pricelevel = order_id_str
            .parse::<OrderId>()
            .map_err(|_| MatchingEngineError::InvalidOrderId(order_id_str.to_string()))?;

        // Cancel the order
        match orderbook.cancel_order(order_id_pricelevel)? {
            Some(cancelled_order) => {
                info!("Order cancelled: id={}, market={}", order_id_str, market_id);

                // Get the cancelled size
                let cancelled_size = match cancelled_order.as_ref() {
                    pricelevel::OrderType::Standard { quantity, .. } => *quantity,
                    _ => 0, // For other order types, we'll handle later
                };

                Ok(CancelOrderResponse {
                    order_id: order_id_str.to_string(),
                    status: "cancelled".to_string(),
                    cancelled_size: Self::format_size(cancelled_size),
                })
            }
            None => {
                warn!("Order not found for cancellation: id={}", order_id_str);
                Err(MatchingEngineError::OrderNotFound(order_id_str.to_string()))
            }
        }
    }

    /// Get the current order book snapshot for a market
    pub fn get_orderbook(&self, market_id: u64, depth: usize) -> Result<OrderBookResponse, MatchingEngineError> {
        debug!("Getting orderbook: market={}, depth={}", market_id, depth);

        // Get the market's order book
        let orderbook = self.get_market(market_id)?;

        // Get top N price levels for bids and asks
        let mut bids = Vec::new();
        let mut asks = Vec::new();

        // Collect all bid prices and sort descending (highest first)
        let mut bid_prices: Vec<u64> = orderbook
            .get_all_orders()
            .iter()
            .filter(|o| matches!(o.side(), Side::Buy))
            .map(|o| o.price())
            .collect();
        bid_prices.sort_by(|a, b| b.cmp(a)); // Descending
        bid_prices.dedup();

        // Collect all ask prices and sort ascending (lowest first)
        let mut ask_prices: Vec<u64> = orderbook
            .get_all_orders()
            .iter()
            .filter(|o| matches!(o.side(), Side::Sell))
            .map(|o| o.price())
            .collect();
        ask_prices.sort(); // Ascending
        ask_prices.dedup();

        // Build bid levels (top N)
        for price in bid_prices.iter().take(depth) {
            let orders = orderbook.get_orders_at_price(*price, Side::Buy);
            let total_size: u64 = orders
                .iter()
                .map(|o| match o.as_ref() {
                    pricelevel::OrderType::Standard { quantity, .. } => *quantity,
                    _ => 0,
                })
                .sum();

            if total_size > 0 {
                bids.push(PriceLevel {
                    price: Self::format_price(*price),
                    size: Self::format_size(total_size),
                });
            }
        }

        // Build ask levels (top N)
        for price in ask_prices.iter().take(depth) {
            let orders = orderbook.get_orders_at_price(*price, Side::Sell);
            let total_size: u64 = orders
                .iter()
                .map(|o| match o.as_ref() {
                    pricelevel::OrderType::Standard { quantity, .. } => *quantity,
                    _ => 0,
                })
                .sum();

            if total_size > 0 {
                asks.push(PriceLevel {
                    price: Self::format_price(*price),
                    size: Self::format_size(total_size),
                });
            }
        }

        // Get last trade price
        let last_price = orderbook
            .last_trade_price()
            .map(Self::format_price);

        Ok(OrderBookResponse {
            market_id,
            bids,
            asks,
            last_price,
            timestamp: crate::utils::current_time_millis(),
        })
    }

    /// Parse price string to u64 (in smallest units)
    /// Example: "95000" -> 95000 * 10^8 (assuming 8 decimals)
    fn parse_price(price_str: &str) -> Result<u64, MatchingEngineError> {
        price_str
            .parse::<f64>()
            .map_err(|_| MatchingEngineError::InvalidPrice(price_str.to_string()))
            .and_then(|price_float| {
                // Convert to u64 with 8 decimal precision
                // Example: 95000.0 -> 9500000000000 (95000 * 10^8)
                let price_u64 = (price_float * 100_000_000.0) as u64;
                if price_u64 == 0 {
                    Err(MatchingEngineError::InvalidPrice("Price must be greater than 0".to_string()))
                } else {
                    Ok(price_u64)
                }
            })
    }

    /// Parse size string to u64 (in smallest units)
    /// Example: "0.1" -> 10000000 (0.1 * 10^8)
    fn parse_size(size_str: &str) -> Result<u64, MatchingEngineError> {
        size_str
            .parse::<f64>()
            .map_err(|_| MatchingEngineError::InvalidSize(size_str.to_string()))
            .and_then(|size_float| {
                // Convert to u64 with 8 decimal precision
                let size_u64 = (size_float * 100_000_000.0) as u64;
                if size_u64 == 0 {
                    Err(MatchingEngineError::InvalidSize("Size must be greater than 0".to_string()))
                } else {
                    Ok(size_u64)
                }
            })
    }

    /// Format price from u64 to string
    /// Example: 9500000000000 -> "95000.00"
    fn format_price(price: u64) -> String {
        let price_float = price as f64 / 100_000_000.0;
        format!("{:.2}", price_float)
    }

    /// Format size from u64 to string
    /// Example: 10000000 -> "0.10000000"
    fn format_size(size: u64) -> String {
        let size_float = size as f64 / 100_000_000.0;
        format!("{:.8}", size_float)
    }

    /// Store a trade record in history (Phase 3.2)
    /// Automatically maintains a maximum of max_trades_per_market trades per market
    pub fn store_trade(&self, trade: TradeRecord) {
        let market_id = trade.market_id;

        // Get or create the trade history for this market
        let mut entry = self.trade_history
            .entry(market_id)
            .or_insert_with(VecDeque::new);

        // Add new trade at the front (most recent)
        entry.push_front(trade.clone());

        // Remove oldest trades if exceeding limit
        if entry.len() > self.max_trades_per_market {
            entry.pop_back();
        }

        debug!("Stored trade {} for market {}", trade.trade_id, market_id);
    }

    /// Get trade history for a market with optional filtering (Phase 3.2)
    pub fn get_market_trades(&self, market_id: u64, query: &TradeHistoryQuery) -> Result<TradeHistoryResponse, MatchingEngineError> {
        // Verify market exists
        let _ = self.get_market(market_id)?;

        // Get trade history for this market
        let trades = self.trade_history
            .get(&market_id)
            .map(|entry| {
                let all_trades = entry.value();
                let mut filtered_trades: Vec<TradeRecord> = all_trades
                    .iter()
                    .filter(|trade| {
                        // Apply time filters
                        let matches_before = query.before.map_or(true, |before_ts| trade.timestamp < before_ts);
                        let matches_after = query.after.map_or(true, |after_ts| trade.timestamp > after_ts);
                        matches_before && matches_after
                    })
                    .cloned()
                    .collect();

                // Apply limit
                let limit = query.get_limit();
                let has_more = filtered_trades.len() > limit;
                filtered_trades.truncate(limit);

                TradeHistoryResponse {
                    trades: filtered_trades.clone(),
                    total_count: filtered_trades.len(),
                    has_more,
                }
            })
            .unwrap_or_else(|| TradeHistoryResponse {
                trades: vec![],
                total_count: 0,
                has_more: false,
            });

        Ok(trades)
    }
}

impl Default for MatchingEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Matching Engine specific errors
#[derive(Debug)]
pub enum MatchingEngineError {
    MarketNotFound(u64),
    OrderNotFound(String),
    InvalidOrderId(String),
    InvalidPrice(String),
    InvalidSize(String),
    InvalidSide(String),
    OrderBookError(OrderBookError),
}

impl std::fmt::Display for MatchingEngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MatchingEngineError::MarketNotFound(id) => write!(f, "Market not found: {}", id),
            MatchingEngineError::OrderNotFound(id) => write!(f, "Order not found: {}", id),
            MatchingEngineError::InvalidOrderId(id) => write!(f, "Invalid order ID: {}", id),
            MatchingEngineError::InvalidPrice(p) => write!(f, "Invalid price: {}", p),
            MatchingEngineError::InvalidSize(s) => write!(f, "Invalid size: {}", s),
            MatchingEngineError::InvalidSide(s) => write!(f, "Invalid side: {}", s),
            MatchingEngineError::OrderBookError(e) => write!(f, "OrderBook error: {:?}", e),
        }
    }
}

impl std::error::Error for MatchingEngineError {}

impl From<OrderBookError> for MatchingEngineError {
    fn from(err: OrderBookError) -> Self {
        MatchingEngineError::OrderBookError(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let engine = MatchingEngine::new();
        assert_eq!(engine.markets.len(), 3);
    }

    #[test]
    fn test_parse_price() {
        assert_eq!(MatchingEngine::parse_price("95000").unwrap(), 9500000000000);
        assert_eq!(MatchingEngine::parse_price("100.5").unwrap(), 10050000000);
        assert!(MatchingEngine::parse_price("invalid").is_err());
        assert!(MatchingEngine::parse_price("0").is_err());
    }

    #[test]
    fn test_parse_size() {
        assert_eq!(MatchingEngine::parse_size("0.1").unwrap(), 10000000);
        assert_eq!(MatchingEngine::parse_size("1.5").unwrap(), 150000000);
        assert!(MatchingEngine::parse_size("invalid").is_err());
        assert!(MatchingEngine::parse_size("0").is_err());
    }

    #[test]
    fn test_format_price() {
        assert_eq!(MatchingEngine::format_price(9500000000000), "95000.00");
        assert_eq!(MatchingEngine::format_price(10050000000), "100.50");
    }

    #[test]
    fn test_format_size() {
        assert_eq!(MatchingEngine::format_size(10000000), "0.10000000");
        assert_eq!(MatchingEngine::format_size(150000000), "1.50000000");
    }
}
