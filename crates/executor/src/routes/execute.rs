use anyhow::Context;
use axum::{routing::post, Json, Router};
use bedrock_core::{
    handle_bedrock_request,
    models::{BedrockRequest, BedrockResponse},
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

    let (mut response, receipt) = handle_bedrock_request(
        request,
        bedrock_core::config::Config {
            rpc_url: rpc_url,
        },
    )
    .unwrap();

    let mut proof_of_task = hex::encode(serde_json::to_vec(&receipt).unwrap());

    send_task(&mut response, &mut proof_of_task)
        .await
        .context("Failed to send task")
        .unwrap();

    Json((response, proof_of_task))
}
