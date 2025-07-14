pub mod config;
mod handlers;
pub mod models;
pub mod types;
mod utils;

use anyhow::Result;
use risc0_steel::host::BlockNumberOrTag;

use config::Config;
use handlers::account_info::handle_account_info_request;
use models::{BedrockOperationType, BedrockRequest, BedrockResponse};
use utils::env::{create_env, CreateEnvParams};

pub use handlers::verify_proof::verify_proof;

use crate::types::ImageId;

pub async fn handle_bedrock_request(
    request: BedrockRequest,
    config: Config,
) -> Result<(BedrockResponse, ImageId)> {
    tracing::info!(
        "Creating Ethereum Environment with RPC URL: {:?} and Block: {:?}",
        config.rpc_url(),
        BlockNumberOrTag::Latest
    );
    let env = create_env(CreateEnvParams {
        rpc_url: config.rpc_url(),
        block_number_or_tag: BlockNumberOrTag::Latest,
    })
    .await;
    tracing::info!("Ethereum Environment created successfully");

    let response = match request.requestType {
        BedrockOperationType::AccountInfo => {
            handle_account_info_request(env, request.data, config).await?
        }
        _ => {
            tracing::error!("Unhandled request type");
            panic!("Unhandled request type");
        }
    };

    Ok(response)
}
