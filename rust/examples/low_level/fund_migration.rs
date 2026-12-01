//! Fund migration for an eligible curve using a low-level instruction.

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
async fn fund_migration() -> ExampleResult {
    let rpc = rpc_client()?;
    let payer = payer()?;

    // Example: Fund migration
    // Assumes global config is initialized and payer is funded
    let mint = pubkey_from_env("TEST_FUND_MIGRATION_MINT")?;

    let ix = FundMigrationInstruction::new(FundMigrationInstructionCtx {
        user: payer.pubkey(),
        mint,
    });

    let recent_blockhash = rpc.get_latest_blockhash().await?;
    let tx_config = TransactionConfig::empty()
        .with_compute_unit_limit(1_400_000)
        .with_loaded_accounts_data_size_limit(64 * 1024 * 1024);
    let message =
        V1Message::try_compile_with_config(&payer.pubkey(), &[ix], recent_blockhash, tx_config)?;
    let tx = VersionedTransaction::try_new(VersionedMessage::V1(message), &[&payer])?;
    let sig = rpc.send_and_confirm_transaction(&tx).await?;
    println!("FundMigration tx: {}", sig);

    Ok(())
}
