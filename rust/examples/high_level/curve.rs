//! Fetch a curve by mint and check that the returned state belongs to it.

use crate::rpc_connection::{ExampleResult, pubkey_from_env, rpc_client};
use lastbuy_sdk::LastBuyClient;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn curve() -> ExampleResult {
    let mint = pubkey_from_env("TEST_MINT")?;
    let client = LastBuyClient::new(rpc_client()?);
    let curve = client.curve(&mint).await?;
    assert_eq!(curve.mint, mint);
    println!("Curve status: {:?}", curve.status);
    Ok(())
}
