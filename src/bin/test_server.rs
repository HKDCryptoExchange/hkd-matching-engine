use axum::{routing::get, Router};
use std::net::SocketAddr;

async fn hello() -> &'static str {
    "Hello, World!"
}

#[tokio::main]
async fn main() {
    println!("🚀 Starting minimal test server on http://0.0.0.0:8080");

    let app = Router::new().route("/", get(hello));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind");

    println!("✅ Server bound, starting to serve...");

    axum::serve(listener, app.into_make_service())
        .await
        .expect("Server failed");
}
