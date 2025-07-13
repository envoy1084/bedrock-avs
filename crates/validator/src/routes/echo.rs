use crate::models::{payload::EchoPayload, response::EchoResponse};
use axum::{routing::post, Json, Router};

pub fn routes() -> Router {
    Router::new().route("/echo", post(echo_handler))
}

async fn echo_handler(Json(payload): Json<EchoPayload>) -> Json<EchoResponse> {
    let payload = Json(payload);

    Json(EchoResponse {
        message: format!("Echo payload received: {:?}", payload.message),
    })
}
