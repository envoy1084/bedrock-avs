use risc0_steel::{
    ethereum::{EthEvmEnv, ETH_SEPOLIA_CHAIN_SPEC},
    host::BlockNumberOrTag,
};
use url::Url;

use crate::types::EthEvmEnvironment;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateEnvParams {
    pub rpc_url: Url,
    pub block_number_or_tag: BlockNumberOrTag,
}

pub async fn create_env(params: CreateEnvParams) -> EthEvmEnvironment {
    EthEvmEnv::builder()
        .rpc(params.rpc_url)
        .chain_spec(&ETH_SEPOLIA_CHAIN_SPEC)
        .block_number_or_tag(params.block_number_or_tag)
        .build()
        .await
        .unwrap()
}
