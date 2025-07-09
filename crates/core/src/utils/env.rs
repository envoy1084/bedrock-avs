use std::str::FromStr;

use risc0_steel::{
    ethereum::{EthEvmEnv, ETH_SEPOLIA_CHAIN_SPEC},
    host::BlockNumberOrTag,
};
use url::Url;

use crate::types::EthEvmEnvironment;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateEnvParams {
    pub rpc_url: String,
    pub block_number_or_tag: BlockNumberOrTag,
}

pub async fn create_env(params: CreateEnvParams) -> EthEvmEnvironment {
    EthEvmEnv::builder()
        .rpc(Url::from_str(&params.rpc_url).unwrap())
        .chain_spec(&ETH_SEPOLIA_CHAIN_SPEC)
        .block_number_or_tag(params.block_number_or_tag)
        .build()
        .await
        .unwrap()
}
