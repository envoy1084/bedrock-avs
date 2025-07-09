use std::{env, net::SocketAddr, sync::Arc};

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub private_key: String,
    pub othentic_client_rpc_address: String,
    pub remote_proving: bool,
    pub rpc_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        // Load from `.env` file if present
        dotenvy::dotenv().ok();

        Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            private_key: env::var("EXECUTOR_PRIVATE_KEY")
                .context("EXECUTOR_PRIVATE_KEY is not set")
                .unwrap(),
            othentic_client_rpc_address: env::var("OTHENTIC_CLIENT_RPC_ADDRESS")
                .context("OTHENTIC_CLIENT_RPC_ADDRESS is not set")
                .unwrap(),
            remote_proving: env::var("REMOTE_PROVING")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(false),
            rpc_url: env::var("RPC_URL").context("RPC_URL is not set").unwrap(),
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
