use tracing_subscriber::{fmt, EnvFilter};

pub fn init() {
    let filter_layer = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    fmt::Subscriber::builder()
        .with_env_filter(filter_layer)
        .with_target(false)
        .with_level(true)
        .init();
}
