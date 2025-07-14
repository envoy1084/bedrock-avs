use std::sync::Arc;

use anyhow::Context;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Clone, Deserialize,PartialEq)]
pub enum ProvingMode {
    Local,
    Bonsai,
    Boundless,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    rpc_url: String,
    proving_mode: ProvingMode,
    boundless_private_key: Option<String>,
    boundless_rpc_url: Option<String>,
}

impl Config {
    pub fn new(rpc_url: String, proving_mode: ProvingMode, boundless_private_key: Option<String>, boundless_rpc_url: Option<String>) -> Self {
        Self {
            rpc_url,
            proving_mode,
            boundless_private_key,
            boundless_rpc_url,
        }
    }
    pub fn rpc_url(&self) -> Url {
        self.rpc_url.parse().context("Invalid RPC URL").unwrap()
    }

    pub fn proving_mode(&self) -> ProvingMode {
        self.proving_mode.clone()
    }

    pub fn to_shared_state(self) -> Arc<Config> {
        Arc::new(self)
    }

    pub fn boundless_private_key(&self) -> Option<&str> {
        self.boundless_private_key.as_deref()
    }

    pub fn boundless_rpc_url(&self) -> Option<&str> {
        self.boundless_rpc_url.as_deref()
    }
}
