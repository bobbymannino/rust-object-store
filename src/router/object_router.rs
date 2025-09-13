use super::AppError;
use axum::{
    Router,
    body::{Body, Bytes},
    extract::Path,
    http::StatusCode,
    routing::get,
};
use tokio::fs;
use tracing::info;

pub fn object_router() -> Router {
    Router::new()
        .route("/{*path}", get(get_object).post(post_object))
        .route("/", get(get_objects))
}

async fn get_objects() -> Result<(StatusCode, Vec<u8>), AppError> {
    info!("Getting objects");

    let mut rd = fs::read_dir(".").await.expect("failed to read '.'");

    while let Some(entry) = rd.next_entry().await.unwrap() {
        let path = entry.path();
        info!("{}", path.display());
    }

    Ok((StatusCode::OK, vec![]))
}

async fn get_object(Path(path): Path<String>) -> Result<(StatusCode, Vec<u8>), AppError> {
    info!("Getting an object from {path}");

    // Path from wildcard starts with leading '/' sometimes; normalize
    let normalized = path.trim_start_matches('/').to_string();

    // Reject empty
    if normalized.is_empty() {
        return Err(AppError::NotFound("<empty>".into()));
    }

    // In a real object store you'd likely join with a configured root directory to
    // avoid directory traversal; omitted here for brevity.
    match fs::metadata(&normalized).await {
        Ok(meta) => {
            if !meta.is_file() {
                return Err(AppError::NotFile(normalized));
            }
        }
        Err(_) => return Err(AppError::NotFound(normalized)),
    }

    match fs::read(&normalized).await {
        Ok(bytes) => Ok((StatusCode::OK, bytes)),
        Err(_) => Err(AppError::ReadFailed(normalized)),
    }
}

async fn post_object(Path(path): Path<String>, body: Bytes) -> Result<StatusCode, AppError> {
    info!("Uploading an object to {path}");

    fs::write(path, body)
        .await
        .expect("Failed to write to object");

    Ok(StatusCode::CREATED)
}
