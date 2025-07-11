use tokio::signal;

pub async fn graceful_shutdown() {
    signal::ctrl_c().await.expect("failed to listen for ctrl-c");
    tracing::warn!("Shutdown signal received");
}
