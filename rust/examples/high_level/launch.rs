//! Launch a fresh Token-2022 mint with a caller-provided qualifying mint keypair.
//! Run the ignored test against a configured cluster with `TEST_RPC_URL` and `TEST_PAYER_PATH`.

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{
    LastBuyClient, constants::WSOL_ID, generate_mint_keypair, instructions::LaunchInstructionArgs,
    types::CurveStatus,
};
use solana_signer::Signer;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn launch() -> ExampleResult {
    let rpc = rpc_client()?;
    let user = payer()?;
    let mint = generate_mint_keypair();
    assert!(mint.pubkey() > WSOL_ID);
    let client = LastBuyClient::new(rpc);
    // Keep repeated runs independent of the 24-hour registry cooldown.
    let token_name = format!("Launch Example {}", mint.pubkey());
    let token_symbol = "HLL";

    client
        .launch(
            &user,
            &mint,
            LaunchInstructionArgs {
                token_name: token_name.clone(),
                token_symbol: token_symbol.into(),
                token_uri: "https://example.invalid/high-level-launch.json".into(),
            },
        )
        .await?;
    let curve = client.curve(&mint.pubkey()).await?;
    assert_eq!(curve.mint, mint.pubkey());
    assert_eq!(curve.creator, user.pubkey());
    assert!(curve.real_reserves_tokens > 0);
    assert_eq!(curve.status, CurveStatus::Active);
    let entry = client
        .token_registry(&token_name, token_symbol)
        .await?
        .ok_or("missing registry entry after launch")?;
    assert_eq!(entry.origin_mint, mint.pubkey());
    assert_eq!(entry.created_at, entry.last_created_at);
    Ok(())
}
