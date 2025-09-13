mod router;

use axum::Router;
use router::router;
use std::{env, net::SocketAddr};
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new().nest("/api", router());

    let port = env::var("PORT").unwrap_or_else(|_| "2212".to_string());
    let port: u16 = port.parse().expect("PORT is not a valid number");
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("Listening on {}", addr);

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");
    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
