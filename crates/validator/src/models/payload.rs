use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct EchoPayload {
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ValidateTaskPayload {
    pub proof_of_task: String,
}
