use serde::Serialize;

/// Response containing order book data
#[derive(Debug, Serialize, Clone)]
pub struct OrderBookResponse {
    /// Market identifier
    pub market_id: u64,

    /// Bid levels (buy orders), sorted by price descending
    pub bids: Vec<PriceLevel>,

    /// Ask levels (sell orders), sorted by price ascending
    pub asks: Vec<PriceLevel>,

    /// Last traded price (if any)
    pub last_price: Option<String>,

    /// Timestamp of this snapshot (microseconds)
    pub timestamp: u64,
}

/// A price level in the order book
#[derive(Debug, Serialize, Clone)]
pub struct PriceLevel {
    /// Price as decimal string
    pub price: String,

    /// Total size at this price level
    pub size: String,
}

/// Health check response
#[derive(Debug, Serialize, Clone)]
pub struct HealthResponse {
    /// Service status: "healthy" or "degraded"
    pub status: String,

    /// Uptime in seconds
    pub uptime_seconds: u64,

    /// Current orders per second throughput
    pub orders_per_second: u64,

    /// Number of active orders in the book
    pub active_orders: u64,

    /// Whether Redis is connected
    pub redis_connected: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_orderbook_response_serialization() {
        let response = OrderBookResponse {
            market_id: 1,
            bids: vec![
                PriceLevel {
                    price: "50000.0".to_string(),
                    size: "1.5".to_string(),
                },
            ],
            asks: vec![
                PriceLevel {
                    price: "50001.0".to_string(),
                    size: "2.0".to_string(),
                },
            ],
            last_price: Some("50000.5".to_string()),
            timestamp: 1699000000,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("50000.0"));
        assert!(json.contains("50001.0"));
    }

    #[test]
    fn test_health_response_serialization() {
        let response = HealthResponse {
            status: "healthy".to_string(),
            uptime_seconds: 3600,
            orders_per_second: 10500,
            active_orders: 1234,
            redis_connected: true,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("healthy"));
        assert!(json.contains("10500"));
    }
}
