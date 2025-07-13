use std::{borrow::Cow, time::Duration};

use alloy::{
    hex,
    signers::{
        k256::{ecdsa::SigningKey, elliptic_curve::generic_array::GenericArray},
        local::PrivateKeySigner,
    },
};

use alloy_primitives::Bytes;
use anyhow::{Context, Ok, Result};
use boundless_market::{storage::PinataStorageProvider, Client};
use risc0_ethereum_contracts::encode_seal;
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts, VerifierContext};

use crate::config::{Config, ProvingMode};

pub async fn prove(
    // env: ExecutorEnv<'_>,
    elf: &[u8],
    stdin: Vec<u8>,
    config: Config,
) -> Result<(Bytes, Bytes)> {
    let res = if matches!(config.proving_mode(), ProvingMode::Boundless) {
        prove_boundless(elf, stdin, config).await
    } else {
        prove_local_bonsai(elf, stdin)
    }
    .context("Failed to prove")?;

    Ok(res)
}

pub fn prove_local_bonsai(elf: &[u8], stdin: Vec<u8>) -> Result<(Bytes, Bytes)> {
    let env: ExecutorEnv<'_> = ExecutorEnv::builder()
        .write_slice(stdin.as_slice())
        .build()
        .context("failed to build executor env")?;

    let prover_opts = ProverOpts::groth16();
    let verifier_context = VerifierContext::default();
    let prove_info = default_prover()
        .prove_with_ctx(env, &verifier_context, elf, &prover_opts)
        .context("Failed to Prove")?;

    let receipt = prove_info.receipt;
    let journal = receipt.clone().journal.bytes;

    let seal = encode_seal(&receipt).context("Failed to encode seal")?;

    Ok((Bytes::from(journal), Bytes::from(seal)))
}

pub async fn prove_boundless(elf: &[u8], stdin: Vec<u8>, config: Config) -> Result<(Bytes, Bytes)> {
    let decoded_key = hex::decode(&config.boundless_private_key().unwrap()).unwrap();
    let signing_key = SigningKey::from_bytes(GenericArray::from_slice(&decoded_key)).unwrap();
    let signer = PrivateKeySigner::from_signing_key(signing_key);

    let client = Client::builder()
        .with_rpc_url("https://1rpc.io/base".parse().unwrap())
        .with_signer(signer)
        .with_storage_provider(Some(PinataStorageProvider::from_env().unwrap()))
        .build()
        .await?;

    let program: Cow<'static, [u8]> = Cow::Owned(elf.to_vec());

    // let program_url = client.upload_program(&program).await?;
    // let input_url = client.upload_input(&stdin).await?;

    let request = client
        .new_request()
        .with_program(program)
        .with_stdin(stdin)
        .with_groth16_proof();

    let (request_id, expires_at) = client
        .submit_onchain(request)
        .await
        .map_err(|e| eprintln!("Error submitting request: {:?}", e))
        .unwrap();

    println!("Request ID: {:?}", request_id);
    println!("Expires at: {:?}", expires_at);

    let (journal, seal) = client
        .wait_for_request_fulfillment(request_id, Duration::from_secs(10), expires_at)
        .await?;

    println!("Journal: {:?}", journal);
    println!("Seal: {:?}", seal);

    Ok((journal, seal))
}
