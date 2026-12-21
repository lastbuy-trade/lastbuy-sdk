#[cfg(feature = "client")]
use {
    solana_message::CompileError,
    solana_pubkey::Pubkey,
    solana_rpc_client::api::client_error::{Error as RpcClientError, TransactionError},
    solana_signature::Signature,
    solana_signer::SignerError,
};

#[cfg(feature = "parse-events")]
#[derive(Debug, thiserror::Error)]
pub enum ParseEventError {
    #[error("Invalid event instruction data")]
    InvalidData,

    #[error("Invalid event instruction discriminator")]
    InvalidInstructionDiscriminator,

    #[error("Invalid event discriminator")]
    InvalidDiscriminator,
}

#[cfg(feature = "math")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MathError {
    #[error("Arithmetic overflow or division by zero")]
    Overflow,

    #[error("Insufficient output amount")]
    InsufficientOutputAmount,
}

#[cfg(feature = "token-metadata")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TokenMetadataError {
    #[error("Token metadata exceeds maximum length")]
    MetadataTooLong,

    #[error("Token name is empty or contains control or invisible characters")]
    InvalidTokenName,

    #[error(
        "Token symbol must be nonempty and use only digits 0-9 and letters from one script (Latin, Cyrillic or Han)"
    )]
    InvalidTokenSymbol,
}

#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[cfg(feature = "parse-events")]
    #[error(transparent)]
    ParseEvent(#[from] ParseEventError),

    #[cfg(feature = "math")]
    #[error(transparent)]
    Math(#[from] MathError),

    #[cfg(feature = "token-metadata")]
    #[error(transparent)]
    TokenMetadata(#[from] TokenMetadataError),

    #[cfg(feature = "client")]
    #[error(transparent)]
    Client(#[from] ClientError),
}

#[cfg(feature = "client")]
#[derive(Debug, thiserror::Error)]
/// Errors raised by the high-level client and transaction processor.
pub enum ClientError {
    #[error(transparent)]
    Rpc(#[from] RpcClientError),

    #[error(transparent)]
    Signer(#[from] SignerError),
    
    #[error(transparent)]
    Message(#[from] CompileError),
    
    #[error("account {address} was not found")]
    AccountNotFound { address: Pubkey },
    
    #[error("account {address} is owned by {actual}, expected {expected}")]
    InvalidOwner {
        address: Pubkey,
        actual: Pubkey,
        expected: Pubkey,
    },
    
    #[error("account {address} has an invalid discriminator")]
    InvalidDiscriminator { address: Pubkey },
    
    #[error("account {address} data could not be decoded: {source}")]
    InvalidAccountData {
        address: Pubkey,
        #[source]
        source: std::io::Error,
    },
    
    #[error("account {address} response data could not be decoded")]
    InvalidRpcAccountData { address: Pubkey },
    
    #[error(
        "transaction was accepted but no confirmation was observed before timeout: {signature}"
    )]
    ConfirmationTimeout { signature: Signature },
    
    #[error(
        "transaction {signature} expired at block height {last_valid_block_height} (current height {current_block_height})"
    )]
    BlockhashExpired {
        signature: Signature,
        last_valid_block_height: u64,
        current_block_height: u64,
    },
    
    #[error("transaction {signature} landed with an error: {source}")]
    TransactionFailed {
        signature: Signature,
        #[source]
        source: TransactionError,
    },
    
    #[error(
        "confirmation request for {signature} returned {returned_slots} status slots; expected one"
    )]
    MalformedConfirmationResponse {
        signature: Signature,
        returned_slots: usize,
    },
    
    #[error(
        "RPC submission for locally signed transaction {signature} failed; transport failures may be ambiguous"
    )]
    SubmissionRpc {
        signature: Signature,
        #[source]
        source: RpcClientError,
    },
    
    #[error("confirmation request for submitted transaction {signature} failed")]
    ConfirmationRpc {
        signature: Signature,
        #[source]
        source: RpcClientError,
    },
    
    #[error("confirmation settings require non-zero timeout and poll interval")]
    InvalidConfirmationSettings,
    
    #[error("signed transaction contained no signature")]
    MissingSignature,

    #[error("percentage basis points must be between 1 and {max}; received {received}")]
    InvalidSellPercentage { received: u16, max: u16 },

    #[error("token account {address} balance {balance} could not be parsed as u64")]
    InvalidTokenBalance {
        address: Pubkey,
        balance: String,
        #[source]
        source: std::num::ParseIntError,
    },

    #[error("sale amount rounds down to zero tokens")]
    ZeroSellAmount,

    #[error("could not build Token-2022 close-account instruction for {address}")]
    CloseTokenAccount {
        address: Pubkey,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

pub type SdkResult<T> = Result<T, SdkError>;
