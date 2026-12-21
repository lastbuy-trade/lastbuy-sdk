//! Launch a fresh curve, fund its migration, and verify its recorded funder.

use crate::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{LastBuyClient, generate_mint_keypair, instructions::LaunchInstructionArgs};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn fund_migration() -> ExampleResult {
    let payer = payer()?;
    let mint = generate_mint_keypair();
    let client = LastBuyClient::new(rpc_client()?);
    let launch = LaunchInstructionArgs {
        token_name: format!("Migration Example {}", mint.pubkey()),
        token_symbol: "MIG".into(),
        token_uri: "https://example.invalid/migration.json".into(),
    };

    client.launch(&payer, &mint, launch).await?;
    client.fund_migration(&payer, mint.pubkey()).await?;
    let curve = client.curve(&mint.pubkey()).await?;
    assert_eq!(curve.migration_funder, payer.pubkey());
    println!("Migration funded by {}", curve.migration_funder);
    Ok(())
}
