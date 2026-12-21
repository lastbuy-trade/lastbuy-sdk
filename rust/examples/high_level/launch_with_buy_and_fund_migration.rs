//! Atomically launch, buy, and fund migration; the configured payer needs enough SOL
//! for account rent, transaction fees, the configured buy amount, and the global
//! migration coverage amount (`raydium_cpmm_migration_coverage_sol`).

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    constants::MIN_SOL_IN_THRESHOLD,
    generate_mint_keypair,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn launch_with_buy_and_fund_migration() -> ExampleResult {
    let rpc = rpc_client()?;
    let user = payer()?;
    let mint = generate_mint_keypair();
    let user_key = user.pubkey();
    let mint_key = mint.pubkey();
    let client = LastBuyClient::new(rpc);

    client
        .launch_with_buy_and_fund_migration(
            &user,
            &mint,
            LaunchInstructionArgs {
                token_name: format!("Funded Launch {mint_key}"),
                token_symbol: "HLF".into(),
                token_uri: "https://example.invalid/high-level-funded-launch.json".into(),
            },
            BuyExactInstructionArgs {
                sol_in: MIN_SOL_IN_THRESHOLD,
                min_tokens_out: 1,
            },
        )
        .await?;
    let curve = client.curve(&mint_key).await?;
    assert_eq!(curve.mint, mint_key);
    assert_eq!(curve.creator, user_key);
    assert_eq!(curve.migration_funder, user_key);
    assert_eq!(curve.last_buyer, user_key);
    assert!(curve.last_buy_sol > 0);
    Ok(())
}
