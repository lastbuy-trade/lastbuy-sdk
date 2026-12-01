//! Claim a previously defined prize as its eligible winner.
//!
//! `TEST_PRIZE_MINT` must have an unclaimed prize with a previously defined
//! winner equal to the configured payer.

use crate::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::LastBuyClient;
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn claim_prize_idempotent() -> ExampleResult {
    let payer = payer()?;
    let mint = pubkey_from_env("TEST_PRIZE_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let before = client.prize_pool(&mint).await?;
    assert!(!before.is_claimed);
    assert_eq!(before.winner, payer.pubkey());

    client.claim_prize_idempotent(&payer, mint).await?;
    let after = client.prize_pool(&mint).await?;
    assert!(after.is_claimed);
    assert_eq!(after.amount_sol, before.amount_sol);
    println!(
        "Prize claimed; recorded amount remains {} lamports",
        after.amount_sol
    );
    Ok(())
}
