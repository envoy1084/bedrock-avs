use std::{env, net::SocketAddr, sync::Arc};

use anyhow::Context;
use bedrock_core::config::ProvingMode;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub private_key: String,
    pub othentic_client_rpc_address: String,
    pub alchemy_api_key: String,
    pub proving_mode: ProvingMode,
    pub boundless_private_key: Option<String>,
    pub boundless_rpc_url: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        // Load from `.env` file if present
        dotenvy::dotenv().ok();

        let mode = env::var("PROVING_MODE")
            .unwrap_or("local".into())
            .to_lowercase();

        let proving_mode = match mode.as_str() {
            "local" => ProvingMode::Local,
            "bonsai" => ProvingMode::Bonsai,
            "boundless" => ProvingMode::Boundless,
            _ => panic!("Invalid proving mode: {}", mode),
        };

        if proving_mode == ProvingMode::Bonsai {
            // Check that BONSAI_API_URL and BONSAI_API_KEY are set if proving mode is Bonsai
            assert!(env::var("BONSAI_API_URL")
                .context("BONSAI_API_URL is not set")
                .is_ok());
            assert!(env::var("BONSAI_API_KEY")
                .context("BONSAI_API_KEY is not set")
                .is_ok());
        }

        let mut boundless_private_key = Option::None;
        let mut boundless_rpc_url = Option::None;

        if proving_mode == ProvingMode::Boundless {
            // Make sure BOUNDLESS_PRIVATE_KEY and PINATA_JWT are set if proving mode is Boundless
            let pk = env::var("BOUNDLESS_PRIVATE_KEY")
                .context("BOUNDLESS_PRIVATE_KEY is not set")
                .unwrap();
            env::var("PINATA_JWT")
                .context("PINATA_JWT is not set")
                .unwrap();
            boundless_rpc_url = Some(env::var("BOUNDLESS_RPC_URL").unwrap());
            boundless_private_key = Some(pk);
        }

        Self {
            host: env::var("EXECUTOR_HOST").unwrap_or("0.0.0.0".into()),
            port: env::var("EXECUTOR_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .context("EXECUTOR_PORT is not set")
                .unwrap(),
            private_key: env::var("PRIVATE_KEY_PERFORMER")
                .context("PRIVATE_KEY_PERFORMER is not set")
                .unwrap(),
            othentic_client_rpc_address: env::var("OTHENTIC_CLIENT_RPC_ADDRESS")
                .context("OTHENTIC_CLIENT_RPC_ADDRESS is not set")
                .unwrap(),

            alchemy_api_key: env::var("ALCHEMY_API_KEY")
                .context("ALCHEMY_API_KEY is not set")
                .unwrap(),
            proving_mode,
            boundless_private_key,
            boundless_rpc_url,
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
