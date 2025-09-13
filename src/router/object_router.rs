use super::AppError;
use axum::{Router, extract::Path, http::StatusCode, routing::get};

pub fn object_router() -> Router {
    Router::new().route("/{*path}", get(get_object))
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
