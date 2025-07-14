use alloy::{hex, primitives::address, providers::ProviderBuilder, sol};

use alloy_primitives::B256;
use alloy_sol_types::SolType;

use risc0_zkvm::sha::Sha256;

use crate::models::ProofOfTask;

sol! {
    #[sol(rpc)]
    contract RiscZeroVerifier {
        error VerificationFailed();

        function verify(bytes calldata seal, bytes32 imageId, bytes32 journalDigest) public;
    }
}

pub fn sha256(data: &[u8]) -> B256 {
    let res = <risc0_zkvm::sha::Impl>::hash_bytes(data);
    B256::from_slice(res.as_bytes())
}

pub async fn verify_proof(proof_encoded: String) -> bool {
    let proof = hex::decode(proof_encoded).unwrap();

    let proof_of_task = <ProofOfTask as SolType>::abi_decode(&proof).unwrap();

    let rpc_url = "https://1rpc.io/eth".parse().unwrap();
    let risc0_verifier_router = address!("0x8EaB2D97Dfce405A1692a21b3ff3A172d593D319");

    let provider = ProviderBuilder::new().connect_http(rpc_url);

    let risc0_verifier = RiscZeroVerifier::new(risc0_verifier_router, provider);

    let journal = proof_of_task.response.journal;
    let seal = proof_of_task.response.seal;
    let image_id = proof_of_task.imageId;

    let journal_digest = sha256(&journal);

    let mut verified = false;

    tracing::info!("Calling RiscZeroVerifier.verify");
    tracing::debug!(
        "RiscZeroVerifier.verify journalDigest: {:?}",
        journal_digest
    );
    tracing::debug!("RiscZeroVerifier.verify seal: {:?}", seal);
    tracing::debug!("RiscZeroVerifier.verify image_id: {:?}", image_id);
    let res = risc0_verifier
        .verify(seal, image_id, journal_digest)
        .call()
        .await;

    match res {
        Ok(_) => {
            tracing::info!("RiscZeroVerifier.verify success");
            verified = true;
        }
        Err(e) => {
            tracing::error!("Error verifying proof: {:?}", e);
        }
    }

    verified
}
