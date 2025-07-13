use std::sync::Arc;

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
}

impl Config {
    pub fn new(rpc_url: String, proving_mode: ProvingMode, boundless_private_key: Option<String>) -> Self {
        Self {
            rpc_url,
            proving_mode,
            boundless_private_key,
        }
    }
    pub fn rpc_url(&self) -> Url {
        self.rpc_url.parse().expect("Invalid RPC URL")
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
}
