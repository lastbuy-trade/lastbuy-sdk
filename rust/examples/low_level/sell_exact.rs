//! Sell the payer’s full existing token balance using low-level instructions.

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
use spl_associated_token_account_interface::address::get_associated_token_address_with_program_id;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn sell_exact() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Sell exact token amount
    // Assumes global config is initialized and payer/fee recipients are funded
    let mint = pubkey_from_env("TEST_SELL_MINT")?;
    let curve: Pubkey = derive_curve(&mint).0;
    let curve_state = fetch_curve(&rpc, &curve).await?;
    let global_config = fetch_global_config(&rpc).await?;

    let fee_recipient_1 = global_config.fees.fee_recipient_1;
    let fee_recipient_2 = global_config.fees.fee_recipient_2;

    let ata = get_associated_token_address_with_program_id(
        &payer.pubkey(),
        &mint,
        &SPL_TOKEN_2022_PROGRAM_ID,
    );
    let tokens_balance = rpc
        .get_token_account_balance(&ata)
        .await?
        .amount
        .parse::<u64>()?;

    let sell_ix = SellExactInstruction::new(
        SellExactInstructionCtx {
            user: payer.pubkey(),
            creator: curve_state.creator,
            mint,
            fee_recipient_1,
            fee_recipient_2,
        },
        SellExactInstructionArgs {
            tokens_in: tokens_balance,
            min_sol_out: 0,
        },
    )?;

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message = V1Message::try_compile_with_config(
        &payer.pubkey(),
        &[sell_ix],
        recent_blockhash,
        tx_config,
    )?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("SellExact tx: {}", sig);

    Ok(())
}
