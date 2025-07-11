use alloy_primitives::{Bytes, B256};
use alloy_sol_types::SolValue;

use anyhow::{Context, Result};
use bedrock_programs::{ACCOUNT_INFO_ELF, ACCOUNT_INFO_ID};
use risc0_ethereum_contracts::encode_seal;
use risc0_steel::Account;
use risc0_zkvm::ExecutorEnv;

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
) -> Result<(BedrockResponse, ImageId)> {
    let request_info = AccountInfoRequest::abi_decode(data.as_ref())
        .context("Failed to decode AccountInfoRequest")
        .unwrap();

    // let mut env = env.clone();
    Account::preflight(request_info.userAddress, &mut env)
        .info()
        .await
        .context("Unable to preflight account")
        .unwrap();

    let input = env.into_input().await.unwrap();

    let executor_env = ExecutorEnv::builder()
        .write(&input)?
        .write(&request_info.userAddress)?
        .build()
        .context("failed to build executor env")?;

    let receipt = prove(executor_env, ACCOUNT_INFO_ELF)
        .await
        .context("Failed to generate Proof")?;

    let seal = encode_seal(&receipt).context("Failed to encode seal")?;
    let journal = &receipt.journal.bytes;

    let response = BedrockResponse {
        version: 1,
        responseType: BedrockOperationType::AccountInfo,
        journal: Bytes::from(journal.to_vec()),
        seal: Bytes::from(seal),
    };

    let image_id = B256::from(&u32_array_to_u8_array(ACCOUNT_INFO_ID));

    Ok((response, image_id))
}
