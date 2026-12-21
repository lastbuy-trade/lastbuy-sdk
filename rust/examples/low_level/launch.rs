//! Launch a new token with the low-level instruction builder.

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{instructions::*, pda::*};
use solana_keypair::{Keypair, Signer};
use solana_message::{
    VersionedMessage,
    v1::{Message as V1Message, TransactionConfig},
};
use solana_transaction::versioned::VersionedTransaction;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn launch() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Launch a new token on the bonding curve
    // Assumes global config is initialized and payer is funded
    let mint = loop {
        let candidate = Keypair::new();
        if lastbuy_sdk::WSOL_ID < candidate.pubkey() {
            break candidate;
        }
    };

    let ix = LaunchInstruction::new(
        LaunchInstructionCtx {
            user: payer.pubkey(),
            mint: mint.pubkey(),
        },
        LaunchInstructionArgs {
            token_name: format!("My Token {}", mint.pubkey()),
            token_symbol: "MTK".to_string(),
            token_uri: "https://example.com/metadata.json".to_string(),
        },
    )?;

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message =
        V1Message::try_compile_with_config(&payer.pubkey(), &[ix], recent_blockhash, tx_config)?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer, &mint])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("Launch tx: {}", sig);
    println!("Curve: {}", derive_curve(&mint.pubkey()).0);

    Ok(())
}
