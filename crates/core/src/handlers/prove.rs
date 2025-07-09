use anyhow::{Context, Result};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts, Receipt, VerifierContext};

pub fn prove_local(env: ExecutorEnv<'_>, elf: &[u8]) -> Result<Receipt> {
    let prover_opts = ProverOpts::groth16();
    let verifier_context = VerifierContext::default();
    let prove_info = default_prover()
        .prove_with_ctx(env, &verifier_context, elf, &prover_opts)
        .context("Failed to prove")
        .unwrap();

    let receipt = prove_info.receipt;

    Ok(receipt)
}

pub fn prove_remote(_env: ExecutorEnv<'_>, _elf: &[u8]) -> Result<Receipt> {
    panic!("Not implemented");
}

pub fn prove(env: ExecutorEnv<'_>, elf: &[u8], remote: bool) -> Result<Receipt> {
    if remote {
        prove_remote(env, elf)
    } else {
        prove_local(env, elf)
    }
}
