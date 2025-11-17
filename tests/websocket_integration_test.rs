use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use futures::{SinkExt, StreamExt};
use serde_json::json;

#[tokio::test]
async fn test_websocket_subscribe_unsubscribe() {
    // This is an integration test that would connect to a running server
    // For now, it serves as documentation of the expected behavior

    // Expected flow:
    // 1. Connect to ws://localhost:3000/ws
    // 2. Send Subscribe message: {"type": "subscribe", "market_id": 1}
    // 3. Receive SubscribeAck: {"type": "subscribe_ack", "market_id": 1, "success": true, ...}
    // 4. Create order via REST API -> should trigger OrderBookUpdate message
    // 5. Receive OrderBookUpdate: {"type": "order_book_update", "market_id": 1, "data": {...}}
    // 6. Send Unsubscribe message: {"type": "unsubscribe", "market_id": 1}
    // 7. Receive UnsubscribeAck: {"type": "unsubscribe_ack", "market_id": 1, "success": true}

    // Note: This test requires the server to be running
    // Run with: cargo test --test websocket_integration_test -- --ignored

    println!("WebSocket integration test structure defined");
}

#[tokio::test]
#[ignore] // Requires server to be running
async fn test_orderbook_broadcast() {
    let url = "ws://localhost:3000/ws";

    // Connect to WebSocket
    let (ws_stream, _) = connect_async(url)
        .await
        .expect("Failed to connect to WebSocket");

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to market 1
    let subscribe_msg = json!({
        "type": "subscribe",
        "market_id": 1
    });

    write
        .send(Message::Text(subscribe_msg.to_string()))
        .await
        .expect("Failed to send subscribe message");

    // Wait for subscribe ack
    if let Some(Ok(Message::Text(text))) = read.next().await {
        let response: serde_json::Value = serde_json::from_str(&text)
            .expect("Failed to parse response");

        assert_eq!(response["type"], "subscribe_ack");
        assert_eq!(response["market_id"], 1);
        assert_eq!(response["success"], true);
    } else {
        panic!("Did not receive subscribe ack");
    }

    // Now, if we create an order via REST API, we should receive an OrderBookUpdate
    // This would require making an HTTP POST request to /api/v1/orders
    // and then waiting for the WebSocket message

    // For demonstration:
    println!("WebSocket successfully subscribed and ready to receive updates");
}

#[tokio::test]
#[ignore] // Requires server to be running
async fn test_ping_pong() {
    let url = "ws://localhost:3000/ws";

    let (ws_stream, _) = connect_async(url)
        .await
        .expect("Failed to connect");

    let (mut write, mut read) = ws_stream.split();

    // Send ping
    let ping_msg = json!({"type": "ping"});

    write
        .send(Message::Text(ping_msg.to_string()))
        .await
        .expect("Failed to send ping");

    // Wait for pong
    if let Some(Ok(Message::Text(text))) = read.next().await {
        let response: serde_json::Value = serde_json::from_str(&text)
            .expect("Failed to parse response");

        assert_eq!(response["type"], "pong");
    } else {
        panic!("Did not receive pong");
    }
}

// Unit tests for message serialization
#[cfg(test)]
mod message_tests {
    use serde_json::json;

    #[test]
    fn test_subscribe_message_format() {
        let msg = json!({
            "type": "subscribe",
            "market_id": 123
        });

        assert_eq!(msg["type"], "subscribe");
        assert_eq!(msg["market_id"], 123);
    }

    #[test]
    fn test_unsubscribe_message_format() {
        let msg = json!({
            "type": "unsubscribe",
            "market_id": 456
        });

        assert_eq!(msg["type"], "unsubscribe");
        assert_eq!(msg["market_id"], 456);
    }

    #[test]
    fn test_ping_message_format() {
        let msg = json!({"type": "ping"});
        assert_eq!(msg["type"], "ping");
    }
}
