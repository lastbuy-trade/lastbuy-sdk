//! Prepare and migrate an eligible curve in one V1 transaction.

use super::accounts::{fetch_curve, fetch_global_config};
use super::rpc_connection::{ExampleResult, payer, pubkey_from_env, rpc_client};
use lastbuy_sdk::{
    SPL_TOKEN_2022_PROGRAM_ID, SPL_TOKEN_PROGRAM_ID, WSOL_ID, instructions::*, pda::*,
};
use solana_keypair::Signer;
use solana_message::{
    VersionedMessage,
    v1::{Message as V1Message, TransactionConfig},
};
use solana_pubkey::Pubkey;
use solana_transaction::versioned::VersionedTransaction;
use spl_associated_token_account_interface::instruction::create_associated_token_account_idempotent;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn migrate() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Prepare migration and migrate (both in same file)
    // IMPORTANT: prepare_migration and migrate are HEAVY instructions.
    // They MUST be executed in a V1 versioned transaction (not legacy) with
    // sufficient compute budget and loaded accounts data size limits (see tests).
    // Order matters: prepare_migration first, then migrate.
    //
    // Assumes global config is initialized, curve is graduated, and accounts are funded.

    let mint = pubkey_from_env("TEST_GRADUATED_MINT")?;
    let curve: Pubkey = derive_curve(&mint).0;
    let curve_state = fetch_curve(&rpc, &curve).await?;
    let global_config = fetch_global_config(&rpc).await?;

    let migration_funder = curve_state.migration_funder;
    let creator = curve_state.creator;
    let fee_recipient_1 = global_config.fees.fee_recipient_1;
    let fee_recipient_2 = global_config.fees.fee_recipient_2;
    let raydium_amm_config = global_config.raydium.raydium_amm_config;
    let raydium_fee_account = global_config.raydium.raydium_fee_account;
    let raydium_cpmm_program = global_config.raydium.raydium_cpmm_program;
    let raydium_lock_program = global_config.raydium.raydium_lock_program;

    // create pool_creator_token_account_0 & pool_creator_token_account_1
    let pool_creator = derive_pool_creator(&migration_funder, &curve).0;
    let ata_0_ix = create_associated_token_account_idempotent(
        &payer.pubkey(),
        &pool_creator,
        &WSOL_ID,
        &SPL_TOKEN_PROGRAM_ID,
    );
    let ata_1_ix = create_associated_token_account_idempotent(
        &payer.pubkey(),
        &pool_creator,
        &mint,
        &SPL_TOKEN_2022_PROGRAM_ID,
    );

    // prepare_migration must be called before migrate
    let prepare_ix = PrepareMigrationInstruction::new(PrepareMigrationInstructionCtx {
        user: payer.pubkey(),
        migration_funder,
        creator,
        mint,
        fee_recipient_1,
        fee_recipient_2,
    });

    let migrate_ix = MigrateInstruction::new(MigrateInstructionCtx {
        user: payer.pubkey(),
        migration_funder,
        mint,
        raydium_amm_config,
        raydium_fee_account,
        raydium_cpmm_program,
        raydium_lock_program,
    });

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message = V1Message::try_compile_with_config(
        &payer.pubkey(),
        &[ata_0_ix, ata_1_ix, prepare_ix, migrate_ix],
        recent_blockhash,
        tx_config,
    )?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("PrepareMigration + Migrate tx: {}", sig);

    Ok(())
}
