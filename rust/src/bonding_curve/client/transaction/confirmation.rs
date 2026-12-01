use solana_rpc_client::{api::config::CommitmentConfig, nonblocking::rpc_client::RpcClient};
use solana_signature::Signature;
use solana_transaction_status_client_types::TransactionStatus;

use crate::error::{ClientError, SdkResult};

use super::ConfirmationConfig;

pub(super) async fn confirm(
    rpc: &RpcClient,
    signature: Signature,
    last_valid_block_height: u64,
    blockhash_commitment: CommitmentConfig,
    config: &ConfirmationConfig,
) -> SdkResult<()> {
    match tokio::time::timeout(
        config.timeout,
        poll(
            rpc,
            signature,
            last_valid_block_height,
            blockhash_commitment,
            config,
        ),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => Err(ClientError::ConfirmationTimeout { signature }.into()),
    }
}

async fn poll(
    rpc: &RpcClient,
    signature: Signature,
    last_valid_block_height: u64,
    blockhash_commitment: CommitmentConfig,
    config: &ConfirmationConfig,
) -> SdkResult<()> {
    let confirmation_commitment = config.commitment.unwrap_or_else(|| rpc.commitment());

    loop {
        let mut transaction_status = signature_status(rpc, signature).await?;
        if transaction_status.is_none() {
            let current_height = rpc
                .get_block_height_with_commitment(blockhash_commitment)
                .await
                .map_err(|source| ClientError::ConfirmationRpc { signature, source })?;

            if current_height > last_valid_block_height {
                transaction_status = signature_status(rpc, signature).await?;

                if transaction_status.is_none() {
                    return Err(ClientError::BlockhashExpired {
                        signature,
                        last_valid_block_height,
                        current_block_height: current_height,
                    }
                    .into());
                }
            }
        }

        if let Some(status) = transaction_status
            && check_status(signature, status, confirmation_commitment)?
        {
            return Ok(());
        }

        tokio::time::sleep(config.poll_interval).await;
    }
}

async fn signature_status(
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
