use std::{env, net::SocketAddr, sync::Arc};

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub private_key: String,
    pub othentic_client_rpc_address: String,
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
            private_key: env::var("EXECUTOR_PRIVATE_KEY").unwrap_or_else(|_| "0x".into()),
            othentic_client_rpc_address: env::var("OTHENTIC_CLIENT_RPC_ADDRESS")
                .unwrap_or_else(|_| "http://127.0.0.1:8545".into()),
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
