use alloy::{
    primitives::{address, Bytes, U256},
    sol_types::SolValue,
};
use bedrock_core::models::{
    AccountInfo, AccountInfoRequest, BedrockOperationType, BedrockRequest, BedrockResponse, Journal,
};
use reqwest::Client;

#[tokio::main]
async fn main() {
    let client = Client::new();

    let account_info_req = AccountInfoRequest {
        userAddress: address!("0x9A36a8EDAF9605F7D4dDC72F4D81463fb6f841d8"),
        chainId: U256::from(11155111),
    }
    .abi_encode();

    let body = BedrockRequest {
        version: 1,
        requestType: BedrockOperationType::AccountInfo,
        chainId: U256::from(11155111),
        data: Bytes::from(account_info_req),
    };

    let response = client
        .post("http://localhost:4003/task/execute")
        .json(&body)
        .send()
        .await
        .unwrap();

    let res = response.json::<BedrockResponse>().await.unwrap();

    println!("Response: {:?}", res);

    let journal = Journal::abi_decode(&res.journal).unwrap();
    let account_info = AccountInfo::abi_decode(&journal.data).unwrap();

    println!("Account info: {:?}", account_info);
}
