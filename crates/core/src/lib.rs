mod handlers;
pub mod models;
mod types;
mod utils;

use anyhow::{Context, Result};
use risc0_steel::host::BlockNumberOrTag;
use risc0_zkvm::Receipt;
use tracing_subscriber::EnvFilter;

use handlers::account_info::handle_account_info_request;
use models::{BedrockOperationType, BedrockRequest, BedrockResponse};
use utils::config::Config;
use utils::env::{create_env, CreateEnvParams};

#[tokio::main]
pub async fn handle_bedrock_request(request: BedrockRequest) -> Result<(BedrockResponse, Receipt)> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = Config::from_env();

    let env = create_env(CreateEnvParams {
        rpc_url: config.rpc_url(),
        block_number_or_tag: BlockNumberOrTag::Latest,
    })
    .await;

    let response = match request.requestType {
        BedrockOperationType::AccountInfo => {
            handle_account_info_request(env, request.data, config.remote_proving_enabled())
                .await
                .context("Failed to handle account info request")?
        }
        _ => {
            panic!("Unhandled request type");
        }
    };

    Ok(response)
}
