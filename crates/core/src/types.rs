use alloy_primitives::B256;
use risc0_steel::{
    alloy::{network::Ethereum, providers::RootProvider},
    ethereum::EthEvmFactory,
    host::{
        db::{ProofDb, ProviderDb},
        HostCommit,
    },
    EvmEnv,
};

pub type EthEvmEnvironment =
    EvmEnv<ProofDb<ProviderDb<Ethereum, RootProvider>>, EthEvmFactory, HostCommit<()>>;

pub type ImageId = B256;
