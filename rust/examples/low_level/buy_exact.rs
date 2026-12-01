//! Submit a buy with an exact SOL amount using low-level instructions.

use super::accounts::{fetch_curve, fetch_global_config};
use super::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{constants::*, instructions::*, pda::*};
use solana_keypair::Signer;
use solana_message::{
    VersionedMessage,
    v1::{Message as V1Message, TransactionConfig},
};
use solana_pubkey::Pubkey;
use solana_transaction::versioned::VersionedTransaction;
use spl_associated_token_account_interface::instruction::create_associated_token_account_idempotent;

const BUY_SOL_LAMPORTS: u64 = 10_000_000;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn buy_exact() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Buy tokens with exact SOL amount
    // Assumes global config is initialized and payer/fee recipients are funded
    let mint = pubkey_from_env("TEST_BUY_MINT")?;
    let curve: Pubkey = derive_curve(&mint).0;
    let curve_state = fetch_curve(&rpc, &curve).await?;
    let global_config = fetch_global_config(&rpc).await?;

    let fee_recipient_1 = global_config.fees.fee_recipient_1;
    let fee_recipient_2 = global_config.fees.fee_recipient_2;

    // Create user's ATA for the mint (idempotent) - needed for buy_exact
    let ata_ix = create_associated_token_account_idempotent(
        &payer.pubkey(),
        &payer.pubkey(),
        &mint,
        &SPL_TOKEN_2022_PROGRAM_ID,
    );

    let buy_ix = BuyExactInstruction::new(
        BuyExactInstructionCtx {
            user: payer.pubkey(),
            creator: curve_state.creator,
            mint,
            fee_recipient_1,
            fee_recipient_2,
        },
        BuyExactInstructionArgs {
            sol_in: BUY_SOL_LAMPORTS, // 0.01 SOL
            min_tokens_out: 0,
        },
    )?;

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message = V1Message::try_compile_with_config(
        &payer.pubkey(),
        &[ata_ix, buy_ix],
        recent_blockhash,
        tx_config,
    )?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("BuyExact tx: {}", sig);

    Ok(())
}
