//! Async RPC helpers and high-level V1 transaction workflows.
use solana_instruction::Instruction;
use solana_pubkey::Pubkey;
use solana_rpc_client::nonblocking::rpc_client::RpcClient;
use solana_signature::Signature;
use solana_signer::Signer;

use crate::error::SdkResult;

mod accounts;
mod config;
mod generated_mint;
mod launch;
mod migration;
mod prize;
mod trade;
mod transaction;

pub use crate::error::ClientError;
pub use config::{LastBuyClientBuilder, LastBuyClientConfig};
pub use generated_mint::generate_mint_keypair;
pub use launch::LaunchMode;
pub use transaction::{ConfirmationConfig, TransactionProcessorConfig};

use transaction::TransactionProcessor;

/// High-level operations for the LastBuy bonding curve program.
///
/// Uses the injected RPC client's URL and commitment. Signers are supplied per operation.
pub struct LastBuyClient {
    rpc: RpcClient,
    processor: TransactionProcessor,
}

impl LastBuyClient {
    /// Create a client with a caller configured nonblocking RPC connection.
    pub fn new(rpc: RpcClient) -> Self {
        Self::new_with_config(rpc, LastBuyClientConfig::default())
    }

    /// Create a client with settings for V1 compilation, RPC submission, and confirmation.
    /// The injected RPC client's URL and commitment remain caller-controlled.
    pub fn new_with_config(rpc: RpcClient, config: LastBuyClientConfig) -> Self {
        Self {
            processor: TransactionProcessor::new(config.into_transaction_processor()),
            rpc,
        }
    }

    /// Create a client from a URL using confirmed commitment and default processor settings.
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::builder(url).build()
    }

    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }

    async fn submit_instructions(
        &self,
        payer: Pubkey,
        instructions: &[Instruction],
        signers: &[&(dyn Signer + Sync)],
    ) -> SdkResult<Signature> {
        self.processor
            .process(&self.rpc, payer, instructions, signers)
            .await
    }
}
