use axum::{
    extract::{ws::WebSocketUpgrade, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use std::sync::Arc;
use tracing::{info, warn};

use crate::config::EvmConfig;
use crate::dto::*;
use crate::evm::{EvmProvider, OrderSide, OrderType, SettlementContract};
use crate::middleware::auth::verify_signature;
use crate::websocket::{handle_websocket_connection, ServerMessage, WsConnectionManager};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// Startup timestamp for uptime calculation
    pub start_time: std::time::Instant,

    /// WebSocket connection manager
    pub ws_manager: Arc<WsConnectionManager>,

    /// Settlement contract client (optional, only if EVM is configured)
    pub settlement_contract: Option<Arc<SettlementContract>>,

    /// EVM configuration (optional)
    pub evm_config: Option<EvmConfig>,

    /// Matching engine instance (manages all order books)
    pub engine: Arc<crate::matching::MatchingEngine>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            start_time: std::time::Instant::now(),
            ws_manager: Arc::new(WsConnectionManager::new()),
            settlement_contract: None,
            evm_config: None,
            engine: Arc::new(crate::matching::MatchingEngine::new()),
        }
    }

    /// Create AppState with EVM integration enabled
    pub async fn with_evm(evm_config: EvmConfig) -> Self {
        info!("Initializing AppState with EVM integration");

        // Validate EVM configuration
        if let Err(e) = evm_config.validate() {
            warn!("EVM configuration validation failed: {}, continuing without EVM", e);
            return Self::new();
        }

        // Try to create EVM provider
        let provider = match EvmProvider::from_config(&evm_config).await {
            Ok(p) => {
                info!("✅ EVM provider connected successfully");
                p
            }
            Err(e) => {
                warn!("Failed to connect to EVM provider: {}, continuing without EVM", e);
                return Self::new();
            }
        };

        // Try to create settlement contract
        let settlement_contract = match SettlementContract::new(&evm_config, provider).await {
            Ok(contract) => {
                info!("✅ Settlement contract initialized at {:?}", contract.address());
                Some(Arc::new(contract))
            }
            Err(e) => {
                warn!("Failed to initialize settlement contract: {}, continuing without on-chain settlement", e);
                None
            }
        };

        Self {
            start_time: std::time::Instant::now(),
            ws_manager: Arc::new(WsConnectionManager::new()),
            settlement_contract,
            evm_config: Some(evm_config),
            engine: Arc::new(crate::matching::MatchingEngine::new()),
        }
    }

    /// Get uptime in seconds
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    /// Start background tasks for WebSocket connection management
    pub fn start_background_tasks(&self) {
        let ws_manager = Arc::clone(&self.ws_manager);

        // Task 1: Periodic ping to all connections (every 30 seconds)
        let _ping_task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
            loop {
                interval.tick().await;
                ws_manager.send_ping_to_all().await;
            }
        });

        // Task 2: Cleanup stale connections (every 60 seconds)
        let ws_manager_cleanup = Arc::clone(&self.ws_manager);
        let _cleanup_task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
            loop {
                interval.tick().await;
                let timeout_ms = 120_000; // 120秒超时
                ws_manager_cleanup.cleanup_stale_connections(timeout_ms).await;
            }
        });

        // Keep tasks alive by preventing their JoinHandles from being dropped immediately
        // These tasks will continue running in the background as long as the Tokio runtime exists
        std::mem::forget(_ping_task);
        std::mem::forget(_cleanup_task);

        info!("WebSocket background tasks started");
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// POST /api/v1/orders - Submit a new order
async fn create_order(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateOrderRequest>,
) -> Result<Json<CreateOrderResponse>, (StatusCode, String)> {
    info!(
        user_id = %req.user_id,
        market_id = req.market_id,
        side = %req.side,
        "Received create order request"
    );

    // 1. Phase 2 MVP: Simplified signature verification
    // TODO Phase 3: Implement full EIP-712 signature verification
    // For now, just validate the timestamp is recent (within 5 minutes)
    let current_time = chrono::Utc::now().timestamp() as u64;
    let time_diff = if current_time > req.timestamp {
        current_time - req.timestamp
    } else {
        req.timestamp - current_time
    };

    if time_diff > 300 {  // 5 minutes = 300 seconds
        return Err((
            StatusCode::UNAUTHORIZED,
            "Timestamp is too old or in the future. Please try again.".to_string(),
        ));
    }

    // 2. Validate order parameters
    if req.leverage < 1 || req.leverage > 100 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Leverage must be between 1 and 100".to_string(),
        ));
    }

    if req.order_type != "limit" && req.order_type != "market" {
        return Err((
            StatusCode::BAD_REQUEST,
            "Order type must be 'limit' or 'market'".to_string(),
        ));
    }

    // Phase 2 MVP: Only support limit orders
    if req.order_type != "limit" {
        return Err((
            StatusCode::BAD_REQUEST,
            "Only limit orders are supported in Phase 2".to_string(),
        ));
    }

    // 3. Submit to matching engine
    let response = match state.engine.create_order(&req) {
        Ok(resp) => resp,
        Err(e) => {
            warn!("Failed to create order: {}", e);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to create order: {}", e),
            ));
        }
    };

    let order_id = response.order_id.clone();

    // 4. Submit to blockchain (if EVM is configured)
    if let Some(contract) = &state.settlement_contract {
        info!("Submitting order to blockchain: {}", order_id);

        // Parse user address
        let trader_address = req.user_id.parse().map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                format!("Invalid user address: {}", e),
            )
        })?;

        // Parse price and size to U256
        use ethers::types::{U256, Bytes};
        let price_u256 = U256::from_dec_str(&req.price).map_err(|_| {
            (StatusCode::BAD_REQUEST, "Invalid price format".to_string())
        })?;

        let size_u256 = U256::from_dec_str(&req.size).map_err(|_| {
            (StatusCode::BAD_REQUEST, "Invalid size format".to_string())
        })?;

        // Convert side and order type
        let side = OrderSide::from(req.side.as_str());
        let order_type = OrderType::from(req.order_type.as_str());

        // Call contract in background (non-blocking)
        let contract_clone = Arc::clone(contract);
        let order_id_clone = order_id.clone();
        let signature_bytes = Bytes::from(hex::decode(req.signature.trim_start_matches("0x")).unwrap_or_default());

        tokio::spawn(async move {
            match contract_clone
                .create_order(
                    &order_id_clone,
                    req.market_id,
                    trader_address,
                    side,
                    order_type,
                    price_u256,
                    size_u256,
                    req.leverage as u8,
                    signature_bytes,
                )
                .await
            {
                Ok(tx_hash) => {
                    info!("✅ Order created on-chain: order_id={}, tx_hash={:?}", order_id_clone, tx_hash);
                }
                Err(e) => {
                    warn!("⚠️ Failed to create order on-chain: {}", e);
                }
            }
        });
    } else {
        info!("EVM not configured, order stored off-chain only");
    }

    info!(order_id = %order_id, status = %response.status, "Order processed");

    // 3.5. Phase 3.2: Store trade records in history
    if !response.matches.is_empty() {
        info!("Storing {} trade records in history", response.matches.len());

        let engine_storage = Arc::clone(&state.engine);
        let market_id_storage = req.market_id;
        let matches_for_storage = response.matches.clone();
        let order_side_storage = req.side.clone();
        let taker_order_id = order_id.clone();

        // Get market symbol for trade records
        let symbol = match market_id_storage {
            1 => "BTCUSDT",
            2 => "ETHUSDT",
            3 => "SOLUSDT",
            _ => "UNKNOWN",
        };

        tokio::spawn(async move {
            for trade_match in matches_for_storage {
                let trade_record = crate::dto::TradeRecord {
                    trade_id: trade_match.match_id.clone(),
                    market_id: market_id_storage,
                    symbol: symbol.to_string(),
                    side: order_side_storage.clone(),
                    price: trade_match.price.clone(),
                    size: trade_match.size.clone(),
                    timestamp: trade_match.timestamp,
                    maker_order_id: trade_match.maker_order_id.clone(),
                    taker_order_id: taker_order_id.clone(),
                };

                engine_storage.store_trade(trade_record);
            }
        });
    }

    // 4. Phase 3.1: Broadcast trade execution messages for each match
    if !response.matches.is_empty() {
        info!("Broadcasting {} trade execution messages", response.matches.len());

        let ws_manager_trades = Arc::clone(&state.ws_manager);
        let market_id_trades = req.market_id;
        let matches_clone = response.matches.clone();
        let order_side = req.side.clone();

        tokio::spawn(async move {
            for trade_match in matches_clone {
                broadcast_trade_execution(
                    &ws_manager_trades,
                    market_id_trades,
                    &trade_match,
                    &order_side,
                ).await;
            }
        });
    }

    // 5. Broadcast orderbook update to WebSocket subscribers
    // Get the latest orderbook snapshot
    let orderbook = state
        .engine
        .get_orderbook(req.market_id, 20)  // Top 20 levels
        .unwrap_or_else(|_| OrderBookResponse {
            market_id: req.market_id,
            bids: vec![],
            asks: vec![],
            last_price: None,
            timestamp: chrono::Utc::now().timestamp_micros() as u64,
        });

    // Spawn broadcasting in background to avoid blocking response
    let ws_manager = Arc::clone(&state.ws_manager);
    let market_id = req.market_id;
    tokio::spawn(async move {
        broadcast_orderbook_update(&ws_manager, market_id, orderbook).await;
    });

    Ok(Json(response))
}

/// DELETE /api/v1/orders/:order_id - Cancel an existing order
async fn cancel_order(
    State(state): State<Arc<AppState>>,
    Path(order_id): Path<String>,
) -> Result<Json<CancelOrderResponse>, (StatusCode, String)> {
    info!(order_id = %order_id, "Received cancel order request");

    // Phase 2 MVP: Try to cancel in all markets (since we don't store user_id -> order mapping yet)
    // TODO Phase 3: Implement proper order tracking with user_id -> order_id -> market_id mapping
    let mut cancel_response = None;
    let mut market_id = 1u64;

    // Try to cancel in each market (1=BTCUSDT, 2=ETHUSDT, 3=SOLUSDT)
    for mid in 1..=3 {
        match state.engine.cancel_order(mid, &order_id) {
            Ok(resp) => {
                cancel_response = Some(resp);
                market_id = mid;
                break;
            }
            Err(_) => continue,  // Order not in this market, try next
        }
    }

    let response = cancel_response.ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            format!("Order not found: {}", order_id),
        )
    })?;

    // Submit cancellation to blockchain (if EVM is configured)
    if let Some(contract) = &state.settlement_contract {
        info!("Submitting order cancellation to blockchain: {}", order_id);

        // TODO: In production, get actual trader address from order lookup
        // For now, use a placeholder address (this should be the order creator's address)
        use ethers::types::Address;
        let trader_address = Address::zero(); // Placeholder - should come from order data

        // Call contract in background (non-blocking)
        let contract_clone = Arc::clone(contract);
        let order_id_clone = order_id.clone();

        tokio::spawn(async move {
            match contract_clone
                .cancel_order(&order_id_clone, trader_address)
                .await
            {
                Ok(tx_hash) => {
                    info!("✅ Order cancelled on-chain: order_id={}, tx_hash={:?}", order_id_clone, tx_hash);
                }
                Err(e) => {
                    warn!("⚠️ Failed to cancel order on-chain: {}", e);
                }
            }
        });
    } else {
        info!("EVM not configured, order cancelled off-chain only");
    }

    // Broadcast orderbook update after cancellation
    let orderbook = state
        .engine
        .get_orderbook(market_id, 20)
        .unwrap_or_else(|_| OrderBookResponse {
            market_id,
            bids: vec![],
            asks: vec![],
            last_price: None,
            timestamp: chrono::Utc::now().timestamp_micros() as u64,
        });

    // Spawn broadcasting in background to avoid blocking response
    let ws_manager = Arc::clone(&state.ws_manager);
    tokio::spawn(async move {
        broadcast_orderbook_update(&ws_manager, market_id, orderbook).await;
    });

    Ok(Json(response))
}

/// GET /api/v1/orderbook/:market_id - Get order book snapshot
async fn get_orderbook(
    State(state): State<Arc<AppState>>,
    Path(market_id): Path<u64>,
) -> Result<Json<OrderBookResponse>, (StatusCode, String)> {
    info!(market_id = market_id, "Received get orderbook request");

    // Get orderbook from matching engine (top 20 levels)
    let orderbook = state
        .engine
        .get_orderbook(market_id, 20)
        .map_err(|e| {
            warn!("Failed to get orderbook: {}", e);
            (
                StatusCode::NOT_FOUND,
                format!("Market not found: {}", market_id),
            )
        })?;

    Ok(Json(orderbook))
}

/// GET /api/v1/trades/market/:market_id - Get trade history for a market (Phase 3.2)
async fn get_market_trades(
    State(state): State<Arc<AppState>>,
    Path(market_id): Path<u64>,
    axum::extract::Query(query): axum::extract::Query<crate::dto::TradeHistoryQuery>,
) -> Result<Json<crate::dto::TradeHistoryResponse>, (StatusCode, String)> {
    info!(
        market_id = market_id,
        limit = query.limit,
        "Received get market trades request"
    );

    // Get trade history from matching engine
    let trades = state
        .engine
        .get_market_trades(market_id, &query)
        .map_err(|e| {
            warn!("Failed to get trade history: {}", e);
            (
                StatusCode::NOT_FOUND,
                format!("Failed to get trades for market {}: {}", market_id, e),
            )
        })?;

    info!(
        "Returning {} trades for market {}",
        trades.total_count, market_id
    );

    Ok(Json(trades))
}

/// GET /api/v1/health - Health check endpoint
async fn health_check(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        uptime_seconds: state.uptime_seconds(),
        orders_per_second: 0, // TODO: Calculate from metrics
        active_orders: 0,     // TODO: Get from matching engine
        redis_connected: true, // TODO: Check Redis connection
    })
}

/// GET /ws - WebSocket upgrade endpoint
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    info!("WebSocket upgrade request received");
    let ws_manager = Arc::clone(&state.ws_manager);

    ws.on_upgrade(move |socket| handle_websocket_connection(socket, ws_manager))
}

/// GET /api/v1/metrics/ws - WebSocket连接统计
async fn websocket_metrics(
    State(state): State<Arc<AppState>>,
) -> Json<WebSocketMetricsResponse> {
    let stats = state.ws_manager.get_stats();
    let now = crate::current_time_millis();

    // TODO: 获取每个市场的订阅数，当前返回空
    let subscriptions_by_market = vec![];

    Json(WebSocketMetricsResponse {
        active_connections: stats.total_connections,
        total_subscriptions: stats.total_subscriptions,
        total_messages: stats.total_messages,
        avg_connection_age_ms: stats.avg_connection_age_ms,
        subscriptions_by_market,
        timestamp: now,
    })
}

/// GET /api/v1/metrics - 系统整体指标
async fn system_metrics(State(state): State<Arc<AppState>>) -> Json<SystemMetricsResponse> {
    let stats = state.ws_manager.get_stats();
    let now = crate::current_time_millis();

    let subscriptions_by_market = vec![];

    let ws_metrics = WebSocketMetricsResponse {
        active_connections: stats.total_connections,
        total_subscriptions: stats.total_subscriptions,
        total_messages: stats.total_messages,
        avg_connection_age_ms: stats.avg_connection_age_ms,
        subscriptions_by_market,
        timestamp: now,
    };

    Json(SystemMetricsResponse {
        uptime_seconds: state.uptime_seconds(),
        websocket: ws_metrics,
        status: "healthy".to_string(),
        timestamp: now,
    })
}

/// Helper function to broadcast orderbook updates to WebSocket subscribers
async fn broadcast_orderbook_update(
    ws_manager: &Arc<WsConnectionManager>,
    market_id: u64,
    orderbook: OrderBookResponse,
) {
    let subscriber_count = ws_manager.subscriber_count(market_id);

    if subscriber_count == 0 {
        return;
    }

    info!(
        market_id = market_id,
        subscribers = subscriber_count,
        "Broadcasting orderbook update"
    );

    let message = ServerMessage::OrderBookUpdate {
        market_id,
        data: orderbook,
    };

    ws_manager.broadcast_to_market(market_id, message).await;
}

/// Helper function to broadcast trade execution to WebSocket subscribers
/// Phase 3.1: Send detailed trade notification for each match
async fn broadcast_trade_execution(
    ws_manager: &Arc<WsConnectionManager>,
    market_id: u64,
    trade_match: &crate::dto::MatchInfo,
    side: &str,
) {
    let subscriber_count = ws_manager.subscriber_count(market_id);

    if subscriber_count == 0 {
        return;
    }

    info!(
        market_id = market_id,
        trade_id = %trade_match.match_id,
        price = %trade_match.price,
        size = %trade_match.size,
        "Broadcasting trade execution"
    );

    let message = ServerMessage::TradeExecution {
        trade_id: trade_match.match_id.clone(),
        market_id,
        price: trade_match.price.clone(),
        size: trade_match.size.clone(),
        side: side.to_string(),
        timestamp: trade_match.timestamp,
    };

    ws_manager.broadcast_to_market(market_id, message).await;
}

/// Create the API router with all endpoints
pub fn create_router() -> Router {
    let state = Arc::new(AppState::new());

    // Start background tasks for WebSocket management
    state.start_background_tasks();

    Router::new()
        .route("/api/v1/orders", post(create_order))
        .route("/api/v1/orders/:order_id", delete(cancel_order))
        .route("/api/v1/orderbook/:market_id", get(get_orderbook))
        .route("/api/v1/trades/market/:market_id", get(get_market_trades))  // Phase 3.2: Trade history
        .route("/api/v1/health", get(health_check))
        .route("/api/v1/metrics", get(system_metrics))
        .route("/api/v1/metrics/ws", get(websocket_metrics))
        .route("/ws", get(ws_handler))  // WebSocket endpoint
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        assert!(state.uptime_seconds() < 1); // Should be very recent
    }

    #[test]
    fn test_app_state_uptime() {
        let state = AppState::new();
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert!(state.uptime_seconds() >= 1);
    }
}
