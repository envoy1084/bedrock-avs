mod app;
mod config;
mod handlers;
mod models;
mod routes;
mod shutdown;
mod utils;

use config::Config;
use utils::logging;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let app = app::build_app(config.clone());

    logging::init();

    let addr = config.addr();
    tracing::info!("🚀 Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown::graceful_shutdown())
        .await
        .unwrap();
}
