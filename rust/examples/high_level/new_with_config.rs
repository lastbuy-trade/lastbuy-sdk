//! Inject a caller-configured nonblocking RPC client into LastBuyClient.

use crate::rpc_connection::{ExampleResult, rpc_client};
use lastbuy_sdk::{
    LastBuyClient, LastBuyClientConfig,
    client::{ConfirmationConfig, TransactionProcessorConfig},
    pda::derive_global_config,
};
use solana_rpc_client::api::config::CommitmentConfig;
use std::time::Duration;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn new_with_config() -> ExampleResult {
    let rpc = rpc_client()?;
    let confirmation = ConfirmationConfig::new(Duration::from_secs(90), Duration::from_secs(1))?
        .with_commitment(CommitmentConfig::confirmed());
    let config = LastBuyClientConfig::default().with_transaction_processor(
        TransactionProcessorConfig::default().with_confirmation(confirmation),
    );
    let client = LastBuyClient::new_with_config(rpc, config);
    let config = client.global_config().await?;
    assert_eq!(config.bump, derive_global_config().1);
    assert_eq!(client.rpc().commitment(), CommitmentConfig::confirmed());
    Ok(())
}
