use std::time::Duration;

use solana_instruction::Instruction;
use solana_message::{
    Hash, VersionedMessage,
    v1::{Message, TransactionConfig},
};
use solana_pubkey::Pubkey;
use solana_rpc_client::{
    api::config::{CommitmentConfig, RpcSendTransactionConfig},
    nonblocking::rpc_client::RpcClient,
};
use solana_signature::Signature;
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use solana_transaction_status_client_types::TransactionStatus;

use crate::error::{ClientError, SdkError, SdkResult};

const DEFAULT_COMPUTE_UNIT_LIMIT: u32 = 1_400_000;
const DEFAULT_LOADED_ACCOUNTS_DATA_SIZE_LIMIT: u32 = 64 * 1024 * 1024;
const DEFAULT_CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_CONFIRMATION_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Confirmation polling options. Timeout covers the entire confirmation phase.
#[derive(Clone, Debug)]
pub struct ConfirmationConfig {
    timeout: Duration,
    poll_interval: Duration,
    commitment: Option<CommitmentConfig>,
}

impl ConfirmationConfig {
    /// Create confirmation settings. Both durations must be greater than zero.
    pub fn new(timeout: Duration, poll_interval: Duration) -> SdkResult<Self> {
        if timeout.is_zero() || poll_interval.is_zero() {
            return Err(ClientError::InvalidConfirmationSettings.into());
        }
        
        Ok(Self {
            timeout,
            poll_interval,
            commitment: None,
        })
    }

    /// Set the commitment to wait for after submission. Defaults to the RPC client's commitment.
    pub fn with_commitment(mut self, commitment: CommitmentConfig) -> Self {
        self.commitment = Some(commitment);
        self
    }
}

impl Default for ConfirmationConfig {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_CONFIRMATION_TIMEOUT,
            poll_interval: DEFAULT_CONFIRMATION_POLL_INTERVAL,
            commitment: None,
        }
    }
}

/// Transaction compilation, RPC send, and confirmation settings.
#[derive(Clone, Debug)]
pub struct TransactionProcessorConfig {
    pub(super) v1_transaction: TransactionConfig,
    pub(super) rpc_send: RpcSendTransactionConfig,
    pub(super) confirmation: Option<ConfirmationConfig>,
}

impl Default for TransactionProcessorConfig {
    fn default() -> Self {
        Self {
            v1_transaction: TransactionConfig::empty()
                .with_compute_unit_limit(DEFAULT_COMPUTE_UNIT_LIMIT)
                .with_loaded_accounts_data_size_limit(DEFAULT_LOADED_ACCOUNTS_DATA_SIZE_LIMIT),
            rpc_send: RpcSendTransactionConfig::default(),
            confirmation: Some(ConfirmationConfig {
                timeout: DEFAULT_CONFIRMATION_TIMEOUT,
                poll_interval: DEFAULT_CONFIRMATION_POLL_INTERVAL,
                commitment: None,
            }),
        }
    }
}

impl TransactionProcessorConfig {
    /// Return the current upstream V1 message transaction config.
    pub fn v1_transaction_config(&self) -> TransactionConfig {
        self.v1_transaction
    }

    /// Set the upstream V1 message transaction config, including compute and data limits.
    pub fn with_v1_transaction_config(mut self, config: TransactionConfig) -> Self {
        self.v1_transaction = config;
        self
    }

    /// Set the upstream RPC send config. Its preflight commitment also selects the blockhash.
    /// `max_retries` controls RPC-node rebroadcasts of this
    /// same signed transaction; it never triggers a new signature or client-side transaction retry.
    pub fn with_rpc_send_config(mut self, config: RpcSendTransactionConfig) -> Self {
        self.rpc_send = config;
        self
    }

    /// Configure node rebroadcast attempts for the same signed transaction. `None` leaves the
    /// policy to the RPC provider; `Some(0)` disables node rebroadcasts.
    pub fn with_max_retries(mut self, max_retries: Option<usize>) -> Self {
        self.rpc_send.max_retries = max_retries;
        self
    }

    /// Wait for confirmation using these settings after RPC submission.
    pub fn with_confirmation(mut self, confirmation: ConfirmationConfig) -> Self {
        self.confirmation = Some(confirmation);
        self
    }

    /// Return the RPC-accepted signature without making confirmation requests.
    pub fn without_confirmation(mut self) -> Self {
        self.confirmation = None;
        self
    }
}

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
        
        let transaction = self.compile_and_sign(
            payer, 
            instructions, 
            blockhash, 
            signers
        )?;
        
        let signature = transaction
            .signatures
            .first()
            .copied()
            .ok_or(ClientError::MissingSignature)?;
        
        Self::send(rpc, &transaction, signature, send_config).await?;

        if let Some(confirmation) = &self.config.confirmation {
            match tokio::time::timeout(
                confirmation.timeout,
                self.confirm(
                    rpc,
                    signature,
                    last_valid_block_height,
                    blockhash_commitment,
                    confirmation,
                ),
            )
            .await
            {
                Ok(result) => result?,
                Err(_) => return Err(ClientError::ConfirmationTimeout { signature }.into()),
            }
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

    async fn confirm(
        &self,
        rpc: &RpcClient,
        signature: Signature,
        last_valid_block_height: u64,
        blockhash_commitment: CommitmentConfig,
        config: &ConfirmationConfig,
    ) -> SdkResult<()> {
        let confirmation_commitment = config.commitment.unwrap_or_else(|| rpc.commitment());

        loop {
            let mut status = self.status(rpc, signature).await?;
            if status.is_none() {
                let current_height = rpc
                    .get_block_height_with_commitment(blockhash_commitment)
                    .await
                    .map_err(|source| ClientError::ConfirmationRpc { signature, source })?;
                
                if current_height > last_valid_block_height {
                    status = self
                        .status(rpc, signature)
                        .await?;
                    
                    if status.is_none() {
                        return Err(ClientError::BlockhashExpired {
                            signature,
                            last_valid_block_height,
                            current_block_height: current_height,
                        }
                        .into());
                    }
                }
            }

            if let Some(status) = status
                && Self::check_status(signature, status, confirmation_commitment)?
            {
                return Ok(());
            }

            tokio::time::sleep(config.poll_interval).await;
        }
    }

    async fn status(
        &self,
        rpc: &RpcClient,
        signature: Signature,
    ) -> SdkResult<Option<TransactionStatus>> {
        let response = rpc
            .get_signature_statuses(&[signature])
            .await
            .map_err(|source| ClientError::ConfirmationRpc { signature, source })?;

        if response.value.len() != 1 {
            return Err(ClientError::MalformedConfirmationResponse {
                signature,
                returned_slots: response.value.len(),
            }
            .into());
        }
        
        Ok(response.value.into_iter().next().flatten())
    }

    fn check_status(
        signature: Signature,
        status: TransactionStatus,
        commitment: CommitmentConfig,
    ) -> SdkResult<bool> {
        if !status.satisfies_commitment(commitment) {
            return Ok(false);
        }

        status
            .status
            .map(|()| true)
            .map_err(|source| ClientError::TransactionFailed { signature, source }.into())
    }
}
