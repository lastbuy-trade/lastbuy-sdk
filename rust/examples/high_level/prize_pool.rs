//! Fetch a mint's prize pool and validate its associated curve identity.

use crate::rpc_connection::{ExampleResult, pubkey_from_env, rpc_client};
use lastbuy_sdk::{LastBuyClient, pda::derive_curve};

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn prize_pool() -> ExampleResult {
    let mint = pubkey_from_env("TEST_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let pool = client.prize_pool(&mint).await?;
    assert_eq!(pool.curve, derive_curve(&mint).0);
    println!("Prize claimed: {}", pool.is_claimed);
    Ok(())
}
