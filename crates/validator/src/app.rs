use crate::routes::register_routes;
use axum::Router;
use tower_http::trace::TraceLayer;

use tracing::Level;

pub fn build_app(config: crate::config::Config) -> Router {
    Router::new()
        .with_state(config.into_shared_state())
        .merge(register_routes())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    tracing::span!(
                        Level::INFO,
                        "request",
                        method = ?request.method(),
                        uri = %request.uri(),
                        version = ?request.version()
                    )
                })
                .on_response(
                    |response: &axum::http::Response<_>,
                     latency: std::time::Duration,
                     _span: &tracing::Span| {
                        tracing::info!(
                            status = %response.status(),
                            elapsed_ms = latency.as_millis(),
                            "response"
                        );
                    },
                )
                .on_request(|request: &axum::http::Request<_>, _span: &tracing::Span| {
                    tracing::info!(
                        method = ?request.method(),
                        uri = %request.uri(),
                        version = ?request.version(),
                        "request"
                    );
                }),
        )
}
