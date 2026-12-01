//! Define the canonical winner and claim its prize atomically.
//!
//! `TEST_DEFINE_AND_CLAIM_MINT` must have an elapsed timer, an active curve,
//! and the payer must be its canonical `last_buyer`.

use crate::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{LastBuyClient, types::CurveStatus};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn define_winner_and_claim_prize_idempotent() -> ExampleResult {
    let payer = payer()?;
    let mint = pubkey_from_env("TEST_DEFINE_AND_CLAIM_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let curve_before = client.curve(&mint).await?;
    assert_eq!(curve_before.status, CurveStatus::Active);
    assert_eq!(curve_before.last_buyer, payer.pubkey());
    let pool_before = client.prize_pool(&mint).await?;
    assert!(!pool_before.is_claimed);

    client
        .define_winner_and_claim_prize_idempotent(&payer, mint)
        .await?;
    let curve_after = client.curve(&mint).await?;
    let pool_after = client.prize_pool(&mint).await?;
    assert_eq!(curve_after.status, CurveStatus::WinnerDefined);
    assert_eq!(pool_after.winner, payer.pubkey());
    assert!(pool_after.is_claimed);
    Ok(())
}
