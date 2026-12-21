//! Atomically launch a fresh mint and make a small exact-SOL initial buy.

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    constants::{MIN_SOL_IN_THRESHOLD, SPL_TOKEN_2022_PROGRAM_ID},
    generate_mint_keypair,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
};
use solana_signer::Signer;
use spl_associated_token_account_interface::address::get_associated_token_address_with_program_id;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn launch_with_buy() -> ExampleResult {
    let rpc = rpc_client()?;
    let user = payer()?;
    let mint = generate_mint_keypair();
    let user_key = user.pubkey();
    let mint_key = mint.pubkey();
    let client = LastBuyClient::new(rpc);

    client
        .launch_with_buy(
            &user,
            &mint,
            LaunchInstructionArgs {
                token_name: format!("Launch Buy {mint_key}"),
                token_symbol: "HLB".into(),
                token_uri: "https://example.invalid/high-level-launch-buy.json".into(),
            },
            BuyExactInstructionArgs {
                sol_in: MIN_SOL_IN_THRESHOLD,
                min_tokens_out: 1,
            },
        )
        .await?;
    let curve = client.curve(&mint_key).await?;
    assert_eq!(curve.mint, mint_key);
    assert_eq!(curve.last_buyer, user_key);
    assert!(curve.last_buy_sol > 0);
    let ata = get_associated_token_address_with_program_id(
        &user_key,
        &mint_key,
        &SPL_TOKEN_2022_PROGRAM_ID,
    );
    let balance = client.rpc().get_token_account_balance(&ata).await?;
    assert!(balance.amount.parse::<u64>()? > 0);
    Ok(())
}
