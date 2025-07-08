#![allow(unused_doc_comments)]
#![no_main]

use alloy_primitives::{Address, Bytes};
use alloy_sol_types::{sol, SolValue};
use risc0_steel::{
    ethereum::{EthEvmInput, ETH_SEPOLIA_CHAIN_SPEC},
    Account, Commitment,
};
use risc0_zkvm::guest::env;

risc0_zkvm::guest::entry!(main);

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

fn main() {
    let input: EthEvmInput = env::read();
    let user_address: Address = env::read();

    let env = input.into_env(&ETH_SEPOLIA_CHAIN_SPEC);

    let account = Account::new(user_address, &env).info();

    let data = AccountInfo {
        userAddress: user_address,
        nonce: account.nonce,
        balance: account.balance,
        codeHash: account.code_hash,
        storageRoot: account.storage_root,
        code: account.code.unwrap_or(Bytes::new()),
    }
    .abi_encode();

    let journal = Journal {
        commitment: env.into_commitment(),
        data: Bytes::from(data),
    };

    env::commit_slice(&journal.abi_encode());
}
