use anyhow::{Context, Result};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts, Receipt, VerifierContext};

pub async fn prove(env: ExecutorEnv<'_>, elf: &[u8]) -> Result<Receipt> {
    let prover_opts = ProverOpts::groth16();
    let verifier_context = VerifierContext::default();
    let prove_info = default_prover()
        .prove_with_ctx(env, &verifier_context, elf, &prover_opts)
        .context("Failed to prove")
        .unwrap();

    let receipt = prove_info.receipt;

    Ok(receipt)
}
