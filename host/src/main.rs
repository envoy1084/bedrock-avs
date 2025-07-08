use std::str::FromStr;

use alloy_primitives::address;
use alloy_sol_types::{sol, SolType};
use anyhow::{Context, Result};
use bedrock_programs::ACCOUNT_INFO_ELF;
use risc0_steel::{
    ethereum::{EthEvmEnv, ETH_SEPOLIA_CHAIN_SPEC},
    Account, Commitment,
};
use risc0_zkvm::{default_executor, ExecutorEnv};
use tracing_subscriber::EnvFilter;
use url::Url;

sol! {
    struct Journal {
        Commitment commitment;
        bytes data;
    }

    struct AccountInfo {
        address userAddress;
        uint64 nonce;
        uint256 balance;
        bytes32 codeHash;
        bytes32 storageRoot;
        bytes code;
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Create an EVM environment from an RPC endpoint defaulting to the latest block.
    let mut env = EthEvmEnv::builder()
        .rpc(Url::from_str("https://1rpc.io/sepolia")?)
        .chain_spec(&ETH_SEPOLIA_CHAIN_SPEC)
        .build()
        .await?;

    let address = address!("9737100D2F42a196DE56ED0d1f6fF598a250E7E4");

    let account = Account::preflight(address, &mut env).info().await?;

    println!("Account info: {:?}", account);

    // Finally, construct the input from the environment.
    let input = env.into_input().await?;

    println!("Running the guest with the constructed input...");
    let session_info = {
        let env = ExecutorEnv::builder()
            .write(&input)
            .unwrap()
            .write(&address)
            .unwrap()
            .build()
            .context("failed to build executor env")?;
        let exec = default_executor();
        exec.execute(env, ACCOUNT_INFO_ELF)
            .context("failed to run executor")?
    };

    let res = Journal::abi_decode(session_info.journal.as_ref()).unwrap();
    println!("Commitment: {:?}", res.commitment);
    println!("Data: {:?}", res.data);

    let decoded_data = AccountInfo::abi_decode(res.data.as_ref()).unwrap();
    println!("User address: {:?}", decoded_data.userAddress);
    println!("Nonce: {:?}", decoded_data.nonce);
    println!("Balance: {:?}", decoded_data.balance);
    println!("Code hash: {:?}", decoded_data.codeHash);
    println!("Storage root: {:?}", decoded_data.storageRoot);
    println!("Code: {:?}", decoded_data.code);

    Ok(())
}
