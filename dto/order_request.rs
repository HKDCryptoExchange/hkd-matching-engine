use serde::{Deserialize, Serialize};

/// Request to create a new order
#[derive(Debug, Deserialize, Clone)]
pub struct CreateOrderRequest {
    /// EVM address of the user (e.g., "0x1234...")
    pub user_id: String,

    /// Market identifier
    pub market_id: u64,

    /// Order side: "buy" or "sell"
    pub side: String,

    /// Price as decimal string (e.g., "50000.5")
    pub price: String,

    /// Size as decimal string (e.g., "1.5")
    pub size: String,

    /// Leverage: 1-100
    pub leverage: u8,

    /// Order type: "limit" or "market"
    pub order_type: String,

    /// EIP-712 signature
    pub signature: String,

    /// Unix timestamp (for replay protection)
    pub timestamp: u64,
}

/// Response after creating an order
#[derive(Debug, Serialize, Clone)]
pub struct CreateOrderResponse {
    /// Unique order identifier
    pub order_id: String,

    /// Order status: "accepted", "filled", "partial"
    pub status: String,

    /// Filled size as decimal string
    pub filled_size: String,

    /// Remaining (unfilled) size as decimal string
    pub remaining_size: String,

    /// Average execution price (if any matches occurred)
    pub average_price: Option<String>,

    /// List of matches that occurred
    pub matches: Vec<MatchInfo>,
}

/// Information about a match/trade
#[derive(Debug, Serialize, Clone)]
pub struct MatchInfo {
    /// Unique match identifier
    pub match_id: String,

    /// Execution price
    pub price: String,

    /// Matched size
    pub size: String,

    /// Maker order ID that was matched against
    pub maker_order_id: String,

    /// Timestamp of the match
    pub timestamp: u64,
}

/// Response after cancelling an order
#[derive(Debug, Serialize, Clone)]
pub struct CancelOrderResponse {
    /// Order ID that was cancelled
    pub order_id: String,

    /// Status: "cancelled"
    pub status: String,

    /// Size that was cancelled (unfilled portion)
    pub cancelled_size: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_order_request_deserialization() {
        let json = r#"{
            "user_id": "0x1234567890123456789012345678901234567890",
            "market_id": 1,
            "side": "buy",
            "price": "50000.0",
            "size": "1.5",
            "leverage": 10,
            "order_type": "limit",
            "signature": "0xabcd...",
            "timestamp": 1699000000
        }"#;

        let req: CreateOrderRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.market_id, 1);
        assert_eq!(req.leverage, 10);
    }

    #[test]
    fn test_create_order_response_serialization() {
        let response = CreateOrderResponse {
            order_id: "order_123".to_string(),
            status: "accepted".to_string(),
            filled_size: "0".to_string(),
            remaining_size: "1.5".to_string(),
            average_price: None,
            matches: vec![],
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("order_123"));
        assert!(json.contains("accepted"));
    }
}
