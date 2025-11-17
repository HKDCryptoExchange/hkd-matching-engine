use serde::{Deserialize, Serialize};
use crate::dto::OrderBookResponse;

/// WebSocket messages from client to server
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// Client subscribes to a market
    Subscribe {
        market_id: u64,
    },

    /// Client unsubscribes from a market
    Unsubscribe {
        market_id: u64,
    },

    /// Ping message for heartbeat
    Ping,

    /// Pong response
    Pong,
}

/// WebSocket messages from server to client
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Server sends orderbook update
    OrderBookUpdate {
        market_id: u64,
        #[serde(flatten)]
        data: OrderBookResponse,
    },

    /// Server sends trade execution
    TradeExecution {
        trade_id: String,
        market_id: u64,
        price: String,
        size: String,
        side: String,  // "buy" or "sell"
        timestamp: u64,
    },

    /// Ping message for heartbeat
    Ping,

    /// Pong response
    Pong,

    /// Subscription confirmation
    SubscribeAck {
        market_id: u64,
        success: bool,
        message: Option<String>,
    },

    /// Unsubscription confirmation
    UnsubscribeAck {
        market_id: u64,
        success: bool,
    },

    /// Error message
    Error {
        code: u16,
        message: String,
    },
}

/// Legacy alias for backward compatibility
pub type WsMessage = ServerMessage;

/// Incremental orderbook update (for optimization)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookDelta {
    pub market_id: u64,
    pub timestamp: u64,
    pub bids_add: Vec<PriceLevel>,
    pub bids_remove: Vec<String>,  // price levels to remove
    pub asks_add: Vec<PriceLevel>,
    pub asks_remove: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: String,
    pub size: String,
    pub orders: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_subscribe_ack() {
        let msg = ServerMessage::SubscribeAck {
            market_id: 1,
            success: true,
            message: Some("OK".to_string()),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("\"type\":\"subscribe_ack\""));
        assert!(json.contains("\"market_id\":1"));
    }

    #[test]
    fn test_serialize_ping() {
        let msg = ServerMessage::Ping;
        let json = serde_json::to_string(&msg).unwrap();
        assert_eq!(json, r#"{"type":"ping"}"#);
    }

    #[test]
    fn test_deserialize_subscribe() {
        let json = r#"{"type":"subscribe","market_id":123}"#;
        let msg: ClientMessage = serde_json::from_str(json).unwrap();
        match msg {
            ClientMessage::Subscribe { market_id } => assert_eq!(market_id, 123),
            _ => panic!("Expected Subscribe message"),
        }
    }
}
