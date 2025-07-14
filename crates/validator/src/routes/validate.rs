use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{routing::post, Json, Router};
use bedrock_core::verify_proof;

use crate::models::{payload::ValidateTaskPayload, response::ValidateTaskResponse};

pub fn routes() -> Router {
    Router::new().route("/task/validate", post(validate_task_handler))
}

async fn validate_task_handler(
    Json(payload): Json<ValidateTaskPayload>,
) -> Result<Json<ValidateTaskResponse>, impl IntoResponse> {
    tracing::info!("Handling validate task request");
    let payload = Json(payload);
    let proof_encoded = payload.0.proofOfTask;

    tracing::info!("Verifying proof");
    let result = verify_proof(proof_encoded).await;
    tracing::info!("Verify proof result: {:?}", result);

    if result == false {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error"));
    } else {
        return Ok(Json(ValidateTaskResponse {
            data: "success".into(),
            error: false,
            message: "success".to_string(),
        }));
    }
}
