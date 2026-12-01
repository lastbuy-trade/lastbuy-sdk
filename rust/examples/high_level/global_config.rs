//! Read and validate the singleton LastBuy global configuration over RPC.

use crate::rpc_connection::{ExampleResult, rpc_url};
use lastbuy_sdk::{LastBuyClient, pda::derive_global_config};

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn global_config() -> ExampleResult {
    let client = LastBuyClient::from_url(rpc_url()?);
    let config = client.global_config().await?;
    assert_eq!(config.bump, derive_global_config().1);
    println!("Protocol version: {}", config.protocol_version);
    println!(
        "Migration threshold: {} lamports",
        config.protocol.migration_threshold_sol
    );
    Ok(())
}
