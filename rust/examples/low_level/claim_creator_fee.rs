//! Claim creator fees from a migrated pool using a low-level instruction.

use super::accounts::fetch_global_config;
use super::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::instructions::*;
use solana_keypair::Signer;
use solana_message::{
    VersionedMessage,
    v1::{Message as V1Message, TransactionConfig},
};
use solana_transaction::versioned::VersionedTransaction;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn claim_creator_fee() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Claim creator fee (after migration)
    // Assumes global config is initialized, curve is migrated, and accounts are funded
    let mint = pubkey_from_env("TEST_MIGRATED_MINT")?;
    let global_config = fetch_global_config(&rpc).await?;

    let fee_recipient_1 = global_config.fees.fee_recipient_1;
    let fee_recipient_2 = global_config.fees.fee_recipient_2;
    let raydium_amm_config = global_config.raydium.raydium_amm_config;
    let raydium_cpmm_program = global_config.raydium.raydium_cpmm_program;
    let raydium_lock_program = global_config.raydium.raydium_lock_program;

    let ix = ClaimCreatorFeeInstruction::new(ClaimCreatorFeeInstructionCtx {
        user: payer.pubkey(),
        mint,
        raydium_amm_config,
        raydium_cpmm_program,
        raydium_lock_program,
        fee_recipient_1,
        fee_recipient_2,
    });

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message =
        V1Message::try_compile_with_config(&payer.pubkey(), &[ix], recent_blockhash, tx_config)?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("ClaimCreatorFee tx: {}", sig);

    Ok(())
}
