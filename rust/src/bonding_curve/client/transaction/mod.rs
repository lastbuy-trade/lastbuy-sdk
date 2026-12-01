mod config;
mod confirmation;

pub use config::{ConfirmationConfig, TransactionProcessorConfig};

use solana_instruction::Instruction;
use solana_message::{Hash, VersionedMessage, v1::Message};
use solana_pubkey::Pubkey;
use solana_rpc_client::{
    api::config::{CommitmentConfig, RpcSendTransactionConfig},
    nonblocking::rpc_client::RpcClient,
};
use solana_signature::Signature;
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

use crate::error::{ClientError, SdkError, SdkResult};

use self::confirmation::confirm;

pub(super) struct TransactionProcessor {
    config: TransactionProcessorConfig,
}

impl TransactionProcessor {
    pub(super) fn new(config: TransactionProcessorConfig) -> Self {
        Self { config }
    }

    pub(super) async fn process(
        &self,
        rpc: &RpcClient,
        payer: Pubkey,
        instructions: &[Instruction],
        signers: &[&(dyn Signer + Sync)],
    ) -> SdkResult<Signature> {
        let mut send_config = self.config.rpc_send;
        let blockhash_commitment = CommitmentConfig {
            commitment: *send_config
                .preflight_commitment
                .get_or_insert(rpc.commitment().commitment),
        };

        let (blockhash, last_valid_block_height) = rpc
            .get_latest_blockhash_with_commitment(blockhash_commitment)
            .await
            .map_err(ClientError::from)?;

        let transaction = self.compile_and_sign(payer, instructions, blockhash, signers)?;
        let signature = transaction
            .signatures
            .first()
            .copied()
            .ok_or(ClientError::MissingSignature)?;

        Self::send(rpc, &transaction, signature, send_config).await?;

        if let Some(confirmation) = &self.config.confirmation {
            confirm(
                rpc,
                signature,
                last_valid_block_height,
                blockhash_commitment,
                confirmation,
            )
            .await?;
        }

        Ok(signature)
    }

    async fn send(
        rpc: &RpcClient,
        transaction: &VersionedTransaction,
        signature: Signature,
        config: RpcSendTransactionConfig,
    ) -> SdkResult<()> {
        rpc.send_transaction_with_config(transaction, config)
            .await
            .map(|_| ())
            .map_err(|source| ClientError::SubmissionRpc { signature, source }.into())
    }

    fn compile_and_sign(
        &self,
        payer: Pubkey,
        instructions: &[Instruction],
        blockhash: Hash,
        signers: &[&(dyn Signer + Sync)],
    ) -> SdkResult<VersionedTransaction> {
        let message = Message::try_compile_with_config(
            &payer,
            instructions,
            blockhash,
            self.config.v1_transaction,
        )
        .map_err(ClientError::from)?;

        VersionedTransaction::try_new(VersionedMessage::V1(message), signers)
            .map_err(ClientError::from)
            .map_err(SdkError::from)
    }
}
