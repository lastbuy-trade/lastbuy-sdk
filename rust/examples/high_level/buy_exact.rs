//! Buy an exact SOL amount from a fresh curve and verify the resulting Token-2022 balance.

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use super::trading_fixture::BUY_LAMPORTS;
use lastbuy_sdk::{
    LastBuyClient,
    constants::{SPL_TOKEN_2022_PROGRAM_ID, WSOL_ID},
    generate_mint_keypair,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
};
use solana_signer::Signer;
use spl_associated_token_account_interface::address::get_associated_token_address_with_program_id;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn buy_exact() -> ExampleResult {
    let rpc = rpc_client()?;
    let user = payer()?;
    let mint = generate_mint_keypair();
    assert!(mint.pubkey() > WSOL_ID);
    let user_key = user.pubkey();
    let mint_key = mint.pubkey();
    let client = LastBuyClient::new(rpc);
    client
        .launch(
            &user,
            &mint,
            LaunchInstructionArgs {
                token_name: "High Level Exact Buy".into(),
                token_symbol: "HEB".into(),
                token_uri: "https://example.invalid/high-level-exact-buy.json".into(),
            },
        )
        .await?;
    client
        .buy_exact(
            &user,
            mint_key,
            BuyExactInstructionArgs {
                sol_in: BUY_LAMPORTS,
                min_tokens_out: 1,
            },
        )
        .await?;
    let curve = client.curve(&mint_key).await?;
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
