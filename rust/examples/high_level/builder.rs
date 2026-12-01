//! Configure a client from an RPC URL with explicit confirmed commitment.

use crate::rpc_connection::{ExampleResult, rpc_url};
use lastbuy_sdk::{LastBuyClient, pda::derive_global_config};
use solana_rpc_client::api::config::CommitmentConfig;
use std::time::Duration;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn builder() -> ExampleResult {
    let client = LastBuyClient::builder(rpc_url()?)
        .commitment(CommitmentConfig::confirmed())
        .request_timeout(Duration::from_secs(30))
        .build();
    let config = client.global_config().await?;
    assert_eq!(config.bump, derive_global_config().1);
    assert_eq!(client.rpc().commitment(), CommitmentConfig::confirmed());
    Ok(())
}
