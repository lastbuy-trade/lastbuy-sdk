//! Async RPC helpers and high-level V1 transaction workflows.
use std::time::Duration;

use solana_rpc_client::{
    api::config::{CommitmentConfig, RpcSendTransactionConfig},
    nonblocking::rpc_client::RpcClient,
};

mod accounts;
mod operations;
mod transaction;

pub use crate::error::ClientError;
pub use transaction::{ConfirmationConfig, TransactionProcessorConfig};

use transaction::TransactionProcessor;

/// Settings owned by the client for V1 compilation, RPC submission, and confirmation.
#[derive(Clone, Debug, Default)]
pub struct LastBuyClientConfig {
    transaction_processor: TransactionProcessorConfig,
}

impl LastBuyClientConfig {
    pub fn with_transaction_processor(mut self, config: TransactionProcessorConfig) -> Self {
        self.transaction_processor = config;
        self
    }

    pub fn transaction_processor(&self) -> &TransactionProcessorConfig {
        &self.transaction_processor
    }
}

/// Builder for a client that creates its RPC connection from a URL.
pub struct LastBuyClientBuilder {
    url: String,
    commitment: CommitmentConfig,
    config: LastBuyClientConfig,
    request_timeout: Option<Duration>,
}

impl LastBuyClientBuilder {
    /// Set the RPC commitment for account reads and the defaults for sending and confirmation.
    pub fn commitment(mut self, commitment: CommitmentConfig) -> Self {
        self.commitment = commitment;
        self
    }

    /// Configure node rebroadcasts. See [`TransactionProcessorConfig::with_max_retries`].
    pub fn max_retries(mut self, max_retries: Option<usize>) -> Self {
        self.config.transaction_processor.rpc_send.max_retries = max_retries;
        self
    }

    /// Set the HTTP timeout for RPC requests made by the created client.
    pub fn request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = Some(timeout);
        self
    }

    /// Use the supplied confirmation settings.
    pub fn confirmation(mut self, confirmation: ConfirmationConfig) -> Self {
        self.config.transaction_processor.confirmation = Some(confirmation);
        self
    }

    /// Return the RPC-accepted signature without confirmation requests.
    pub fn without_confirmation(mut self) -> Self {
        self.config.transaction_processor.confirmation = None;
        self
    }

    /// Set the upstream V1 message transaction config.
    pub fn v1_transaction_config(mut self, config: solana_message::v1::TransactionConfig) -> Self {
        self.config.transaction_processor.v1_transaction = config;
        self
    }

    /// Set RPC send behavior. Its preflight commitment also selects the blockhash.
    pub fn rpc_send_config(mut self, config: RpcSendTransactionConfig) -> Self {
        self.config.transaction_processor.rpc_send = config;
        self
    }

    pub fn build(self) -> LastBuyClient {
        let rpc = match self.request_timeout {
            Some(timeout) => {
                RpcClient::new_with_timeout_and_commitment(self.url, timeout, self.commitment)
            }
            None => RpcClient::new_with_commitment(self.url, self.commitment),
        };
        LastBuyClient::new_with_config(rpc, self.config)
    }
}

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
            processor: TransactionProcessor::new(config.transaction_processor),
            rpc,
        }
    }

    /// Create a client from a URL using confirmed commitment and default processor settings.
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::builder(url).build()
    }

    pub fn builder(url: impl Into<String>) -> LastBuyClientBuilder {
        LastBuyClientBuilder {
            url: url.into(),
            commitment: CommitmentConfig::confirmed(),
            config: LastBuyClientConfig::default(),
            request_timeout: None,
        }
    }

    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }
}
