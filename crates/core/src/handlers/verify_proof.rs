use alloy_sol_types::SolType;

use crate::models::ProofOfTask;

pub async fn verify_proof(proof: String) -> bool {
    let proof_of_task = ProofOfTask::abi_decode(proof.as_bytes()).unwrap();

    let _response = proof_of_task.response;
    let _image_id = proof_of_task.imageId;

    // TODO: Call Smart Contract to verify proof

    true
}
