use core_engine::routes::create_router;
use core_engine::config::ServerConfig;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("🚀 Peak Pilot Matching Engine - REST API Server");
    info!("📊 ZES-39: REST API + WebSocket + EVM Integration");

    // Load configuration
    let config = ServerConfig::default();
    let bind_addr = config.bind_address();

    info!(
        "⚙️  Configuration loaded - Port: {}, CORS: {}",
        config.port, config.enable_cors
    );

    // Create router with all endpoints
    let app = create_router();

    info!("📋 Registered endpoints:");
    info!("   POST   /api/v1/orders");
    info!("   DELETE /api/v1/orders/:order_id");
    info!("   GET    /api/v1/orderbook/:market_id");
    info!("   GET    /api/v1/health");
    info!("   GET    /api/v1/metrics");
    info!("   GET    /api/v1/metrics/ws");
    info!("   WS     /ws (WebSocket real-time updates)");

    // Start server
    info!("🌐 Server starting on http://{}", bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| {
            panic!("Failed to bind to {}: {}", bind_addr, e);
        });

    info!("✅ Server is ready to accept connections");
    info!("📍 Health check: http://{}/api/v1/health", bind_addr);

    // Use axum 0.6 API
    axum::Server::from_tcp(listener.into_std().unwrap())
        .unwrap()
        .serve(app.into_make_service())
        .await
        .unwrap_or_else(|e| {
            panic!("Server error: {}", e);
        });
}
