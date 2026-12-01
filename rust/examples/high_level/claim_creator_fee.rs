//! Claim creator fees for a migrated curve as its migration funder.
//!
//! `TEST_MIGRATED_MINT` must be migrated and its migration funder must match
//! `TEST_PAYER_PATH`. A zero-fee claim can still succeed when no CPMM fees accrued.

use crate::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    pda::{derive_curve, derive_pool_creator},
    types::CurveStatus,
};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn claim_creator_fee() -> ExampleResult {
    let payer = payer()?;
    let mint = pubkey_from_env("TEST_MIGRATED_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let curve = client.curve(&mint).await?;
    assert_eq!(curve.status, CurveStatus::Migrated);
    assert_eq!(curve.migration_funder, payer.pubkey());

    let signature = client.claim_creator_fee(&payer, mint).await?;
    let pool_creator = derive_pool_creator(&curve.migration_funder, &derive_curve(&mint).0).0;
    let state = client.pool_creator_state(&pool_creator).await?;
    assert!(!state.is_fee_claim_locked);
    println!("Creator fee claim: {signature}");
    Ok(())
}
