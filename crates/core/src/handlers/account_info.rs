use alloy_primitives::Bytes;
use alloy_sol_types::SolValue;

use anyhow::{Context, Result};
use bedrock_programs::ACCOUNT_INFO_ELF;
use risc0_ethereum_contracts::encode_seal;
use risc0_steel::Account;
use risc0_zkvm::{ExecutorEnv, Receipt};

use crate::handlers::prove::prove;
use crate::models::{AccountInfoRequest, BedrockOperationType, BedrockResponse};
use crate::types::EthEvmEnvironment;

pub async fn handle_account_info_request(
    mut env: EthEvmEnvironment,
    data: Bytes,
    remote_prove: bool,
) -> Result<(BedrockResponse, Receipt)> {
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

    let receipt = prove(executor_env, ACCOUNT_INFO_ELF, remote_prove).context("Failed to prove")?;

    let seal = encode_seal(&receipt).context("Failed to encode seal")?;
    let journal = &receipt.journal.bytes;

    let response = BedrockResponse {
        version: 1,
        responseType: BedrockOperationType::AccountInfo,
        journal: Bytes::from(journal.to_vec()),
        seal: Bytes::from(seal),
    };

    Ok((response, receipt))
}
