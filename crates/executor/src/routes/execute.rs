use alloy::sol_types::SolValue;
use anyhow::Context;
use axum::{routing::post, Json, Router};
use bedrock_core::{
    handle_bedrock_request,
    models::{BedrockRequest, ProofOfTask},
};

use crate::{config::Config, handlers::send_task::send_task};

pub fn routes() -> Router {
    Router::new().route("/task/execute", post(execute_task_handler))
}

async fn execute_task_handler(Json(payload): Json<BedrockRequest>) -> Json<ProofOfTask> {
    tracing::info!("Handling execute task request");
    let payload = Json(payload);
    let request = payload.0;

    tracing::info!("Loading config from env");
    let config = Config::from_env();
    tracing::info!("Config loaded successfully");

    let rpc_url = config.get_rpc_url(request.chainId.to());

    let bedrock_config = bedrock_core::config::Config::new(
        rpc_url,
        config.proving_mode,
        config.boundless_private_key,
        config.boundless_rpc_url,
    );

    tracing::info!("Start handling bedrock request");
    let (response, image_id) = handle_bedrock_request(request, bedrock_config)
        .await
        .unwrap();
    tracing::info!("Bedrock request handled successfully");

    let proof_of_task = ProofOfTask {
        response: response.clone(),
        imageId: image_id,
    };

    let proof_of_task_encoded = ProofOfTask::abi_encode(&proof_of_task);

    let stringified_proof_of_task = hex::encode(proof_of_task_encoded);

    tracing::info!("Sending task to AVS RPC Network");
    send_task(response, stringified_proof_of_task)
        .await
        .context("Failed to send task")
        .unwrap();
    tracing::info!("Task sent successfully");

    Json(proof_of_task)
}
