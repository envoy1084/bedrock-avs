use axum::{routing::post, Json, Router};
use bedrock_core::{
    handle_bedrock_request,
    models::{BedrockRequest, BedrockResponse},
};

pub fn routes() -> Router {
    Router::new().route("/task/execute", post(execute_task_handler))
}

async fn execute_task_handler(Json(payload): Json<BedrockRequest>) -> Json<BedrockResponse> {
    let payload = Json(payload);
    let request = payload.0;

    let res = handle_bedrock_request(request).unwrap();

    Json(res)
}
