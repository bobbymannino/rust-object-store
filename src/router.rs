mod object_router;

use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use serde::Serialize;

use crate::router::object_router::object_router;

pub fn router() -> Router {
    Router::new()
        .route("/health", get(get_health))
        .nest("/objects", object_router())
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
pub enum AppError {
    NotFound(String),
    NotFile(String),
    ReadFailed(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::NotFound(p) => (
                StatusCode::NOT_FOUND,
                Json(ErrorBody {
                    code: "NOT_FOUND",
                    message: format!("File not found: {}", p),
                }),
            ),
            AppError::NotFile(p) => (
                StatusCode::BAD_REQUEST,
                Json(ErrorBody {
                    code: "NOT_A_FILE",
                    message: format!("Path is not a file: {}", p),
                }),
            ),
            AppError::ReadFailed(p) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody {
                    code: "READ_ERROR",
                    message: format!("Failed to read file: {}", p),
                }),
            ),
        }
        .into_response()
    }
}
