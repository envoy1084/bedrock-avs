use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct ValidateTaskPayload {
    pub proof_of_task: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ValidateTaskResponse {
    pub data: String,
    pub error: bool,
    pub message: String,
}

#[tokio::main]
async fn main() {
    let client = Client::new();

    let proof_encoded = "";

    let body = ValidateTaskPayload {
        proof_of_task: proof_encoded.to_string(),
    };

    let response = client
        .post("http://localhost:4002/task/validate")
        .json(&body)
        .send()
        .await
        .unwrap();

    let res = response.json::<ValidateTaskResponse>().await.unwrap();

    println!("Response: {:?}", res);
}
