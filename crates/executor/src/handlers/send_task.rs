use crate::config::Config;

use alloy::{
    hex::{self, encode},
    primitives::{keccak256, Bytes},
    signers::{
        k256::{ecdsa::SigningKey, elliptic_curve::generic_array::GenericArray},
        local::PrivateKeySigner,
        Signer,
    },
    sol_types::SolValue,
};
use anyhow::Result;
use bedrock_core::models::BedrockResponse;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
struct JsonRpcResponse {
    jsonrpc: String,
    result: Option<serde_json::Value>,
    error: Option<JsonRpcError>,
    id: u64,
}

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
struct JsonRpcError {
    code: i64,
    message: String,
}

pub async fn send_task(response: BedrockResponse, proof_of_task: String) -> Result<()> {
    let config = Config::from_env();

    let task_definition_id: i32 = 0;

    let decoded_key = hex::decode(&config.private_key).unwrap();
    let signing_key = SigningKey::from_bytes(GenericArray::from_slice(&decoded_key)).unwrap();
    let signer = PrivateKeySigner::from_signing_key(signing_key);

    let performer_address = signer.address();
    let result = Bytes::from(response.abi_encode());

    let values = (
        proof_of_task.to_string(),
        &result,
        performer_address,
        task_definition_id,
    );

    let encoded_data = values.abi_encode_params();

    let message_hash = keccak256(&encoded_data);

    let signature = signer.sign_hash(&message_hash).await.unwrap();
    let signature_bytes = signature.as_bytes();
    let serialized_signature = format!("0x{}", encode(signature_bytes));

    let params = vec![
        json!(proof_of_task),
        json!(result),
        json!(task_definition_id),
        json!(performer_address.to_checksum(None)),
        json!(serialized_signature),
    ];

    let rpc_client = Client::new();

    let body = json!({
        "jsonrpc": "2.0",
        "method": "sendTask",
        "params": params,
        "id": 1
    });

    let response = rpc_client
        .post(config.othentic_client_rpc_address)
        .json(&body)
        .send()
        .await
        .unwrap();

    let rpc_response: JsonRpcResponse = response.json().await.unwrap();

    tracing::debug!("RPC response: {:?}", rpc_response);

    if let Some(error) = rpc_response.error {
        return Err(anyhow::anyhow!("RPC error: {:?}", error));
    }

    Ok(())
}
