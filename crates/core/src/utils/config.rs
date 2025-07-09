use std::env;

use serde::Deserialize;
use url::Url;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    rpc_url: String,
    remote_proving: bool,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            rpc_url: env::var("RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".into()),
            remote_proving: env::var("REMOTE_PROVING")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(false),
        }
    }

    pub fn rpc_url(&self) -> Url {
        self.rpc_url.parse().expect("Invalid RPC URL")
    }

    pub fn remote_proving_enabled(&self) -> bool {
        self.remote_proving
    }
}
