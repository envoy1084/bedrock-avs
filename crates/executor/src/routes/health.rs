use axum::{routing::get, Router};

pub fn routes() -> Router {
    Router::new().route("/health", get(handler))
}

async fn handler() -> &'static str {
    tracing::info!("Handling health check request");
    return "ok";
}
