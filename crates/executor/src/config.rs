use std::{env, net::SocketAddr, sync::Arc};

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub private_key: String,
    pub othentic_client_rpc_address: String,
    pub alchemy_api_key: String,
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
            alchemy_api_key: env::var("ALCHEMY_API_KEY")
                .context("ALCHEMY_API_KEY is not set")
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

    pub fn get_rpc_url(&self, chain_id: u128) -> String {
        let prefix = match chain_id {
            1 => "https://eth-mainnet.g.alchemy.com/v2/",
            11155111 => "https://eth-sepolia.g.alchemy.com/v2/",
            137 => "https://polygon-mainnet.g.alchemy.com/v2/",
            80002 => "https://polygon-amoy.g.alchemy.com/v2/",
            10 => "https://opt-mainnet.g.alchemy.com/v2/",
            11155420 => "https://opt-sepolia.g.alchemy.com/v2/",
            42161 => "https://arb-mainnet.g.alchemy.com/v2/",
            421613 => "https://arb-sepolia.g.alchemy.com/v2/",
            43114 => "https://avax-mainnet.g.alchemy.com/v2/",
            43113 => "https://avax-fuji.g.alchemy.com/v2/",
            8453 => "https://base-mainnet.g.alchemy.com/v2/",
            84532 => "https://base-sepolia.g.alchemy.com/v2/",
            324 => "https://zksync-mainnet.g.alchemy.com/v2/",
            300 => "https://zksync-testnet.g.alchemy.com/v2/",
            100 => "https://gnosis-mainnet.g.alchemy.com/v2/",
            10200 => "https://gnosis-chiado.g.alchemy.com/v2/",
            56 => "https://bnb-mainnet.g.alchemy.com/v2/",
            97 => "https://bnb-testnet.g.alchemy.com/v2/",
            _ => panic!("Unsupported chain id: {}", chain_id),
        };

        format!("{}{}", prefix, self.alchemy_api_key)
    }
}
