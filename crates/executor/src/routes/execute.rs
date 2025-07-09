use crate::models::payload::{EchoPayload, EchoResponse};
use axum::{routing::post, Json, Router};

pub fn routes() -> Router {
    Router::new().route("/task/execute", post(execute_task_handler))
}

async fn execute_task_handler(Json(payload): Json<EchoPayload>) -> Json<EchoResponse> {
    let payload = Json(payload);

    Json(EchoResponse {
        message: format!("Echo payload received: {:?}", payload),
    })
}
