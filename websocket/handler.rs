use axum::extract::ws::{Message as AxumMessage, WebSocket};
use futures::{stream::StreamExt, SinkExt};
use std::sync::Arc;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::websocket::manager::WsConnectionManager;
use crate::websocket::message::{ClientMessage, ServerMessage};

/// Handle a new WebSocket connection
pub async fn handle_websocket_connection(
    socket: WebSocket,
    ws_manager: Arc<WsConnectionManager>,
) {
    let (ws_sender, mut ws_receiver) = socket.split();

    // Register connection
    let conn_id = ws_manager.register_connection(ws_sender).await;

    info!("New WebSocket connection: {}", conn_id);

    // Handle incoming messages
    while let Some(msg_result) = ws_receiver.next().await {
        match msg_result {
            Ok(msg) => {
                if !handle_message(&ws_manager, &conn_id, msg).await {
                    break;
                }
            }
            Err(e) => {
                error!("WebSocket error for connection {}: {}", conn_id, e);
                break;
            }
        }
    }

    // Cleanup on disconnect
    ws_manager.unregister_connection(&conn_id).await;
    info!("WebSocket connection closed: {}", conn_id);
}

/// Handle a single WebSocket message
async fn handle_message(
    ws_manager: &Arc<WsConnectionManager>,
    conn_id: &Uuid,
    msg: AxumMessage,
) -> bool {
    match msg {
        AxumMessage::Text(text) => {
            debug!("Received text message from {}: {}", conn_id, text);
            handle_text_message(ws_manager, conn_id, &text).await
        }
        AxumMessage::Binary(_) => {
            warn!("Received binary message from {} (not supported)", conn_id);
            true
        }
        AxumMessage::Ping(data) => {
            debug!("Received ping from {}", conn_id);
            // axum automatically handles pong responses
            true
        }
        AxumMessage::Pong(_) => {
            debug!("Received pong from {}", conn_id);
            true
        }
        AxumMessage::Close(frame) => {
            info!("Received close frame from {}: {:?}", conn_id, frame);
            false  // Signal to close connection
        }
    }
}

/// Handle text messages (JSON)
async fn handle_text_message(
    ws_manager: &Arc<WsConnectionManager>,
    conn_id: &Uuid,
    text: &str,
) -> bool {
    // Update activity timestamp
    ws_manager.update_activity(conn_id);

    let client_msg: ClientMessage = match serde_json::from_str(text) {
        Ok(msg) => msg,
        Err(e) => {
            error!("Failed to parse message from {}: {}", conn_id, e);
            ws_manager
                .send_to_connection(
                    conn_id,
                    ServerMessage::Error {
                        code: 400,
                        message: format!("Invalid JSON: {}", e),
                    },
                )
                .await;
            return true;
        }
    };

    handle_client_message(ws_manager, conn_id, client_msg).await;
    true
}

/// Handle parsed WebSocket messages from client
async fn handle_client_message(
    ws_manager: &Arc<WsConnectionManager>,
    conn_id: &Uuid,
    msg: ClientMessage,
) {
    match msg {
        ClientMessage::Subscribe { market_id } => {
            info!("Connection {} subscribing to market {}", conn_id, market_id);
            let success = ws_manager.subscribe(conn_id, market_id).await;

            ws_manager
                .send_to_connection(
                    conn_id,
                    ServerMessage::SubscribeAck {
                        market_id,
                        success,
                        message: if success {
                            Some(format!("Successfully subscribed to market {}", market_id))
                        } else {
                            Some("Subscription failed".to_string())
                        },
                    },
                )
                .await;
        }

        ClientMessage::Unsubscribe { market_id } => {
            info!("Connection {} unsubscribing from market {}", conn_id, market_id);
            let success = ws_manager.unsubscribe(conn_id, market_id).await;

            ws_manager
                .send_to_connection(
                    conn_id,
                    ServerMessage::UnsubscribeAck {
                        market_id,
                        success,
                    },
                )
                .await;
        }

        ClientMessage::Ping => {
            debug!("Ping received from {}", conn_id);
            ws_manager
                .send_to_connection(conn_id, ServerMessage::Pong)
                .await;
        }

        ClientMessage::Pong => {
            debug!("Pong received from {}", conn_id);
            ws_manager.update_pong(conn_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_compiles() {
        // Basic compilation test
        assert!(true);
    }
}
