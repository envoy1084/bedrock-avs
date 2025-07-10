use serde::Deserialize;
use url::Url;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub rpc_url: String,
}

impl Config {
    pub fn rpc_url(&self) -> Url {
        self.rpc_url.parse().expect("Invalid RPC URL")
    }
}
