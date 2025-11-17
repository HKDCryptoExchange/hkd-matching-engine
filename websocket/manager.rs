use axum::extract::ws::{Message, WebSocket};
use dashmap::DashMap;
use futures::{stream::SplitSink, SinkExt};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::websocket::message::ServerMessage;

/// Connection information
#[derive(Debug, Clone)]
pub struct Connection {
    pub id: Uuid,
    pub connected_at: u64,
    pub last_activity: u64,  // 最后活动时间
    pub last_pong: u64,      // 最后pong响应时间
    pub subscriptions: HashSet<u64>,  // market_ids
    pub message_count: u64,  // 消息计数
}

/// WebSocket connection manager
pub struct WsConnectionManager {
    /// Active connections: connection_id -> WebSocket sender
    connections: Arc<DashMap<Uuid, Arc<RwLock<SplitSink<WebSocket, Message>>>>>,

    /// Connection metadata
    connection_info: Arc<DashMap<Uuid, Connection>>,

    /// Subscriptions: market_id -> Set<connection_id>
    subscriptions: Arc<DashMap<u64, HashSet<Uuid>>>,
}

impl WsConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(DashMap::new()),
            connection_info: Arc::new(DashMap::new()),
            subscriptions: Arc::new(DashMap::new()),
        }
    }

    /// Register a new WebSocket connection
    pub async fn register_connection(
        &self,
        ws_sender: SplitSink<WebSocket, Message>,
    ) -> Uuid {
        let conn_id = Uuid::new_v4();
        let now = crate::current_time_millis();

        self.connections
            .insert(conn_id, Arc::new(RwLock::new(ws_sender)));

        self.connection_info.insert(
            conn_id,
            Connection {
                id: conn_id,
                connected_at: now,
                last_activity: now,
                last_pong: now,
                subscriptions: HashSet::new(),
                message_count: 0,
            },
        );

        info!("WebSocket connection registered: {}", conn_id);
        conn_id
    }

    /// Unregister a connection
    pub async fn unregister_connection(&self, conn_id: &Uuid) {
        // Remove from all subscriptions
        if let Some(conn_info) = self.connection_info.get(conn_id) {
            for market_id in &conn_info.subscriptions {
                self.subscriptions
                    .entry(*market_id)
                    .and_modify(|subs| {
                        subs.remove(conn_id);
                    });
            }
        }

        self.connections.remove(conn_id);
        self.connection_info.remove(conn_id);

        info!("WebSocket connection unregistered: {}", conn_id);
    }

    /// Subscribe connection to a market
    pub async fn subscribe(&self, conn_id: &Uuid, market_id: u64) -> bool {
        // Update connection info
        let result = self.connection_info.get_mut(conn_id);
        if let Some(mut conn_info) = result {
            conn_info.value_mut().subscriptions.insert(market_id);
        } else {
            warn!("Attempted to subscribe non-existent connection: {}", conn_id);
            return false;
        }

        // Update subscriptions map
        self.subscriptions
            .entry(market_id)
            .or_insert_with(|| HashSet::new())
            .insert(*conn_id);

        info!("Connection {} subscribed to market {}", conn_id, market_id);
        true
    }

    /// Unsubscribe connection from a market
    pub async fn unsubscribe(&self, conn_id: &Uuid, market_id: u64) -> bool {
        // Update connection info
        let result = self.connection_info.get_mut(conn_id);
        if let Some(mut conn_info) = result {
            conn_info.value_mut().subscriptions.remove(&market_id);
        } else {
            return false;
        }

        // Update subscriptions map
        self.subscriptions
            .entry(market_id)
            .and_modify(|subs| {
                subs.remove(conn_id);
            });

        info!("Connection {} unsubscribed from market {}", conn_id, market_id);
        true
    }

    /// Send message to a specific connection
    pub async fn send_to_connection(&self, conn_id: &Uuid, message: ServerMessage) -> bool {
        if let Some(sender) = self.connections.get(conn_id) {
            let json = match serde_json::to_string(&message) {
                Ok(j) => j,
                Err(e) => {
                    error!("Failed to serialize message: {}", e);
                    return false;
                }
            };

            let mut sender = sender.write().await;
            match sender.send(Message::Text(json)).await {
                Ok(_) => {
                    debug!("Message sent to connection {}", conn_id);
                    true
                }
                Err(e) => {
                    error!("Failed to send message to {}: {}", conn_id, e);
                    false
                }
            }
        } else {
            warn!("Attempted to send to non-existent connection: {}", conn_id);
            false
        }
    }

    /// Broadcast message to all subscribers of a market
    pub async fn broadcast_to_market(&self, market_id: u64, message: ServerMessage) {
        let subscribers = match self.subscriptions.get(&market_id) {
            Some(subs) => subs.clone(),
            None => {
                debug!("No subscribers for market {}", market_id);
                return;
            }
        };

        let subscriber_count = subscribers.len();
        debug!("Broadcasting to {} subscribers of market {}", subscriber_count, market_id);

        for conn_id in subscribers.iter() {
            self.send_to_connection(conn_id, message.clone()).await;
        }

        info!("Broadcast complete: market {}, {} recipients", market_id, subscriber_count);
    }

    /// Get number of active connections
    pub fn connection_count(&self) -> usize {
        self.connections.len()
    }

    /// Get number of subscribers for a market
    pub fn subscriber_count(&self, market_id: u64) -> usize {
        self.subscriptions
            .get(&market_id)
            .map(|subs| subs.len())
            .unwrap_or(0)
    }

    /// Get all active connections (for monitoring)
    pub fn get_all_connections(&self) -> Vec<Connection> {
        self.connection_info
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    }

    /// Update connection activity timestamp
    pub fn update_activity(&self, conn_id: &Uuid) {
        if let Some(mut conn) = self.connection_info.get_mut(conn_id) {
            conn.value_mut().last_activity = crate::current_time_millis();
            conn.value_mut().message_count += 1;
        }
    }

    /// Update connection pong timestamp
    pub fn update_pong(&self, conn_id: &Uuid) {
        if let Some(mut conn) = self.connection_info.get_mut(conn_id) {
            conn.value_mut().last_pong = crate::current_time_millis();
        }
    }

    /// Check for stale connections and return their IDs
    /// 连接被认为是陈旧的如果：
    /// 1. 超过60秒没有pong响应
    /// 2. 超过120秒没有任何活动
    pub fn get_stale_connections(&self, timeout_ms: u64) -> Vec<Uuid> {
        let now = crate::current_time_millis();
        let pong_timeout = 60_000; // 60秒pong超时

        self.connection_info
            .iter()
            .filter(|entry| {
                let conn = entry.value();
                let no_pong = (now - conn.last_pong) > pong_timeout;
                let no_activity = (now - conn.last_activity) > timeout_ms;
                no_pong || no_activity
            })
            .map(|entry| *entry.key())
            .collect()
    }

    /// Clean up stale connections
    pub async fn cleanup_stale_connections(&self, timeout_ms: u64) -> usize {
        let stale_connections = self.get_stale_connections(timeout_ms);
        let count = stale_connections.len();

        for conn_id in stale_connections {
            info!("Cleaning up stale connection: {}", conn_id);
            self.unregister_connection(&conn_id).await;
        }

        if count > 0 {
            info!("Cleaned up {} stale connections", count);
        }

        count
    }

    /// Send ping to all connections
    pub async fn send_ping_to_all(&self) {
        let connection_ids: Vec<Uuid> = self.connections
            .iter()
            .map(|entry| *entry.key())
            .collect();

        for conn_id in connection_ids {
            let _ = self.send_to_connection(&conn_id, ServerMessage::Ping).await;
        }

        debug!("Sent ping to {} connections", self.connection_count());
    }

    /// Get connection statistics
    pub fn get_stats(&self) -> ConnectionStats {
        let now = crate::current_time_millis();
        let connections = self.get_all_connections();

        let total_messages: u64 = connections.iter().map(|c| c.message_count).sum();
        let avg_age_ms = if !connections.is_empty() {
            connections.iter().map(|c| now - c.connected_at).sum::<u64>() / connections.len() as u64
        } else {
            0
        };

        ConnectionStats {
            total_connections: connections.len(),
            total_subscriptions: self.subscriptions.len(),
            total_messages,
            avg_connection_age_ms: avg_age_ms,
        }
    }
}

/// Connection statistics
#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub total_connections: usize,
    pub total_subscriptions: usize,
    pub total_messages: u64,
    pub avg_connection_age_ms: u64,
}

impl Default for WsConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_subscribe_unsubscribe() {
        let manager = WsConnectionManager::new();
        let conn_id = Uuid::new_v4();

        // Manually insert connection info for testing
        manager.connection_info.insert(
            conn_id,
            Connection {
                id: conn_id,
                connected_at: 0,
                last_activity: 0,
                last_pong: 0,
                subscriptions: HashSet::new(),
                message_count: 0,
            },
        );

        // Subscribe
        let result = manager.subscribe(&conn_id, 1).await;
        assert!(result);
        assert_eq!(manager.subscriber_count(1), 1);

        // Unsubscribe
        let result = manager.unsubscribe(&conn_id, 1).await;
        assert!(result);
        assert_eq!(manager.subscriber_count(1), 0);
    }

    #[tokio::test]
    async fn test_connection_count() {
        let manager = WsConnectionManager::new();
        assert_eq!(manager.connection_count(), 0);

        let conn_id = Uuid::new_v4();
        manager.connection_info.insert(
            conn_id,
            Connection {
                id: conn_id,
                connected_at: 0,
                last_activity: 0,
                last_pong: 0,
                subscriptions: HashSet::new(),
                message_count: 0,
            },
        );

        // Note: We can't easily test connection count increase without real WebSocket
        // This is tested in integration tests
    }
}
