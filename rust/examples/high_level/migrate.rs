//! Prepare and migrate a graduated, migration-funded curve in one client call.
//!
//! `TEST_GRADUATED_MINT` must name a graduated, funded, unmigrated curve. The
//! RPC cluster must have the Raydium CPMM accounts referenced by its config.

use crate::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    pda::{derive_curve, derive_pool_creator},
    types::CurveStatus,
};

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn migrate() -> ExampleResult {
    let payer = payer()?;
    let mint = pubkey_from_env("TEST_GRADUATED_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let before = client.curve(&mint).await?;
    assert_eq!(before.status, CurveStatus::Graduated);
    assert_ne!(before.migration_funder, solana_pubkey::Pubkey::default());

    client.migrate(&payer, mint).await?;

    let curve = client.curve(&mint).await?;
    assert_eq!(curve.status, CurveStatus::Migrated);
    let pool_creator = derive_pool_creator(&curve.migration_funder, &derive_curve(&mint).0).0;
    let state = client.pool_creator_state(&pool_creator).await?;
    assert!(!state.is_fee_claim_locked);
    println!("Curve migrated; pool creator fees unlocked");
    Ok(())
}
