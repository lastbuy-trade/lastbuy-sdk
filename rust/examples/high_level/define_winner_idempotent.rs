//! Define the canonical winner once the last-buy timer has elapsed.
//!
//! `TEST_WINNER_MINT` must have an active curve whose timer elapsed. The
//! canonical winner is the curve's `last_buyer`, which must be the configured payer.

use crate::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{LastBuyClient, types::CurveStatus};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn define_winner_idempotent() -> ExampleResult {
    let payer = payer()?;
    let mint = pubkey_from_env("TEST_WINNER_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let before = client.curve(&mint).await?;
    let expected_winner = before.last_buyer;
    assert_eq!(before.status, CurveStatus::Active);
    assert_eq!(expected_winner, payer.pubkey());
    assert_ne!(expected_winner, solana_pubkey::Pubkey::default());

    client.define_winner_idempotent(&payer, mint).await?;
    let curve = client.curve(&mint).await?;
    let pool = client.prize_pool(&mint).await?;
    assert_eq!(curve.status, CurveStatus::WinnerDefined);
    assert_eq!(pool.winner, expected_winner);
    println!("Canonical winner: {}", pool.winner);
    Ok(())
}
