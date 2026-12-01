//! Read the fee-lock state for a migrated mint's derived pool creator.

use crate::rpc_connection::{ExampleResult, pubkey_from_env, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    pda::{derive_curve, derive_pool_creator},
};

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn pool_creator_state() -> ExampleResult {
    let mint = pubkey_from_env("TEST_MIGRATED_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let curve = client.curve(&mint).await?;
    let pool_creator = derive_pool_creator(&curve.migration_funder, &derive_curve(&mint).0).0;
    let state = client.pool_creator_state(&pool_creator).await?;
    assert!(
        !state.is_fee_claim_locked,
        "migrated pool creator fees should be unlocked"
    );
    println!("Pool creator fee claim is unlocked");
    Ok(())
}
