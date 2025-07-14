use std::{env, net::SocketAddr, sync::Arc};

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        // Load from `.env` file if present
        dotenvy::dotenv().ok();

        Self {
            host: env::var("VALIDATOR_HOST").unwrap_or("0.0.0.0".into()),
            port: env::var("VALIDATOR_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .context("VALIDATOR_PORT is not set")
                .unwrap(),
        }
    }

    /// Convenience method to get full socket address
    pub fn addr(&self) -> SocketAddr {
        format!("{}:{}", self.host, self.port)
            .parse()
            .expect("Invalid host/port")
    }

    pub fn into_shared_state(self) -> Arc<Config> {
        Arc::new(self)
    }
}
