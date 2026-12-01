use std::time::Duration;

use solana_message::v1::TransactionConfig;
use solana_rpc_client::api::config::{CommitmentConfig, RpcSendTransactionConfig};

use crate::error::{ClientError, SdkResult};

const DEFAULT_COMPUTE_UNIT_LIMIT: u32 = 1_400_000;
const DEFAULT_LOADED_ACCOUNTS_DATA_SIZE_LIMIT: u32 = 64 * 1024 * 1024;
const DEFAULT_CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(60);
const DEFAULT_CONFIRMATION_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Confirmation polling options. Timeout covers the entire confirmation phase.
#[derive(Clone, Debug)]
pub struct ConfirmationConfig {
    pub(super) timeout: Duration,
    pub(super) poll_interval: Duration,
    pub(super) commitment: Option<CommitmentConfig>,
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
            confirmation: Some(ConfirmationConfig::default()),
        }
    }
}

impl TransactionProcessorConfig {
    pub fn v1_transaction_config(&self) -> TransactionConfig {
        self.v1_transaction
    }

    /// Set the upstream V1 message transaction config, including compute and data limits.
    pub fn with_v1_transaction_config(mut self, config: TransactionConfig) -> Self {
        self.v1_transaction = config;
        self
    }

    /// Set RPC send behavior. Its preflight commitment also selects the blockhash.
    pub fn with_rpc_send_config(mut self, config: RpcSendTransactionConfig) -> Self {
        self.rpc_send = config;
        self
    }

    /// Configure RPC node rebroadcasts of the same signed transaction.
    /// `None` uses the provider's policy. `Some(0)` disables rebroadcasts.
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
