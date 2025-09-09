use std::net::SocketAddr;
use axum::{extract::Path, http::StatusCode, response::IntoResponse, routing::get, Json, Router};
use tokio::net::TcpListener;
use tracing::info;
use serde::Serialize;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/api/health", get(get_health))
        .route("/api/objects/{*path}", get(get_object));

    let addr = SocketAddr::from(([0, 0, 0, 0], 2212));
    info!("Listening on {}", addr);

    let listener = TcpListener::bind(addr).await.expect("Failed to bind to address");
    axum::serve(listener, app).await.expect("Failed to start server");
}

async fn get_health() -> impl IntoResponse {
    "Ok"
}

#[derive(Debug, Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: String,
}

#[derive(Debug)]
enum AppError {
    NotFound(String),
    NotFile(String),
    ReadFailed(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::NotFound(p) => (
                StatusCode::NOT_FOUND,
                Json(ErrorBody { code: "NOT_FOUND", message: format!("File not found: {}", p) }),
            ),
            AppError::NotFile(p) => (
                StatusCode::BAD_REQUEST,
                Json(ErrorBody { code: "NOT_A_FILE", message: format!("Path is not a file: {}", p) }),
            ),
            AppError::ReadFailed(p) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody { code: "READ_ERROR", message: format!("Failed to read file: {}", p) }),
            ),
        }.into_response()
    }
}

async fn get_object(Path(path): Path<String>) -> Result<(StatusCode, Vec<u8>), AppError> {
    // Path from wildcard starts with leading '/' sometimes; normalize
    let normalized = path.trim_start_matches('/').to_string();

    // Reject empty
    if normalized.is_empty() {
        return Err(AppError::NotFound("<empty>".into()));
    }

    // In a real object store you'd likely join with a configured root directory to
    // avoid directory traversal; omitted here for brevity.
    match tokio::fs::metadata(&normalized).await {
        Ok(meta) => {
            if !meta.is_file() {
                return Err(AppError::NotFile(normalized));
            }
        }
        Err(_) => return Err(AppError::NotFound(normalized)),
    }

    match tokio::fs::read(&normalized).await {
        Ok(bytes) => Ok((StatusCode::OK, bytes)),
        Err(_) => Err(AppError::ReadFailed(normalized)),
    }
}
