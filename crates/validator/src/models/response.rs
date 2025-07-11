use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct EchoResponse {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ValidateTaskResponse {
    pub data: serde_json::Value,
    pub error: bool,
    pub message: String,
}
