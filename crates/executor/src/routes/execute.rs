use alloy::sol_types::SolValue;
use anyhow::Context;
use axum::{routing::post, Json, Router};
use bedrock_core::{
    handle_bedrock_request,
    models::{BedrockRequest, BedrockResponse, ProofOfTask},
};

use crate::{config::Config, handlers::send_task::send_task};

pub fn routes() -> Router {
    Router::new().route("/task/execute", post(execute_task_handler))
}

async fn execute_task_handler(
    Json(payload): Json<BedrockRequest>,
) -> Json<(BedrockResponse, String)> {
    let payload = Json(payload);
    let request = payload.0;

    let config = Config::from_env();
    let rpc_url = config.get_rpc_url(request.chainId.to());

    let (mut response, image_id) =
        handle_bedrock_request(request, bedrock_core::config::Config { rpc_url: rpc_url }).unwrap();

    let proof_of_task = ProofOfTask::abi_encode(&ProofOfTask {
        response: response.clone(),
        imageId: image_id,
    });

    let mut stringified_proof_of_task = String::from_utf8(proof_of_task).unwrap();

    send_task(&mut response, &mut stringified_proof_of_task)
        .await
        .context("Failed to send task")
        .unwrap();

    Json((response, stringified_proof_of_task))
}
