use alloy_primitives::{Bytes, B256};
use alloy_sol_types::SolValue;

use anyhow::{Context, Result};
use bedrock_programs::{ACCOUNT_INFO_ELF, ACCOUNT_INFO_ID};
use risc0_steel::Account;
use risc0_zkvm::serde::to_vec;

use crate::config::Config;
use crate::handlers::prove::prove;
use crate::models::{AccountInfoRequest, BedrockOperationType, BedrockResponse};
use crate::types::{EthEvmEnvironment, ImageId};

fn u32_array_to_u8_array(input: [u32; 8]) -> [u8; 32] {
    let mut output = [0u8; 32];
    for (i, word) in input.iter().enumerate() {
        output[i * 4..(i + 1) * 4].copy_from_slice(&word.to_le_bytes());
    }
    output
}

pub async fn handle_account_info_request(
    mut env: EthEvmEnvironment,
    data: Bytes,
    config: Config,
) -> Result<(BedrockResponse, ImageId)> {
    tracing::info!("Handling AccountInfo request");
    let request_info = AccountInfoRequest::abi_decode(data.as_ref())
        .context("Failed to decode AccountInfoRequest")?;

    tracing::info!("Preflighting account: {:?}", request_info.userAddress);
    Account::preflight(request_info.userAddress, &mut env)
        .info()
        .await
        .context("Unable to preflight account")?;

    let input = env.into_input().await?;

    let mut stdin: Vec<u8> = Vec::new();
    stdin.extend(bytemuck::cast_slice(&to_vec(&input)?));
    stdin.extend(bytemuck::cast_slice(&to_vec(&request_info.userAddress)?));

    tracing::info!("Start Generating proof");
    let (journal, seal) = prove(ACCOUNT_INFO_ELF, stdin, config).await?;
    tracing::info!("Proof generated successfully");

    let response = BedrockResponse {
        version: 1,
        responseType: BedrockOperationType::AccountInfo,
        journal: journal,
        seal: seal,
    };

    let image_id = B256::from(u32_array_to_u8_array(ACCOUNT_INFO_ID));

    Ok((response, image_id))
}
