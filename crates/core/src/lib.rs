pub mod config;
mod handlers;
pub mod models;
pub mod types;
mod utils;

use anyhow::{Context, Result};
use risc0_steel::host::BlockNumberOrTag;
use tracing_subscriber::EnvFilter;

use config::Config;
use handlers::account_info::handle_account_info_request;
use models::{BedrockOperationType, BedrockRequest, BedrockResponse};
use utils::env::{create_env, CreateEnvParams};

pub use handlers::verify_proof::verify_proof;

use crate::types::ImageId;

#[tokio::main]
pub async fn handle_bedrock_request(
    request: BedrockRequest,
    config: Config,
) -> Result<(BedrockResponse, ImageId)> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let env = create_env(CreateEnvParams {
        rpc_url: config.rpc_url(),
        block_number_or_tag: BlockNumberOrTag::Latest,
    })
    .await;

    let response = match request.requestType {
        BedrockOperationType::AccountInfo => handle_account_info_request(env, request.data)
            .await
            .context("Failed to handle account info request")?,
        _ => {
            panic!("Unhandled request type");
        }
    };

    Ok(response)
}
