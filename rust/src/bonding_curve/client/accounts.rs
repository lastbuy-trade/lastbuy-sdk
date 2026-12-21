use borsh::BorshDeserialize;
use solana_pubkey::Pubkey;
use solana_rpc_client::{
    api::config::{RpcAccountInfoConfig, UiAccountEncoding},
    nonblocking::rpc_client::RpcClient,
};

use super::LastBuyClient;
use crate::{
    accounts::{CurveState, GlobalConfig, PoolCreatorState, PrizePool, TokenRegistryEntry},
    constants::{ANCHOR_DISCRIMINATOR_SIZE, PROGRAM_ID},
    error::{ClientError, SdkResult},
    extentions::Discriminator,
    pda::*,
    token_metadata,
};

async fn read_account<T: BorshDeserialize + Discriminator>(
    rpc: &RpcClient,
    address: Pubkey,
) -> SdkResult<T> {
    read_optional_account(rpc, address)
        .await?
        .ok_or_else(|| ClientError::AccountNotFound { address }.into())
}

async fn read_optional_account<T: BorshDeserialize + Discriminator>(
    rpc: &RpcClient,
    address: Pubkey,
) -> SdkResult<Option<T>> {
    let response = rpc
        .get_ui_account_with_config(
            &address,
            RpcAccountInfoConfig {
                encoding: Some(UiAccountEncoding::Base64),
                commitment: Some(rpc.commitment()),
                ..RpcAccountInfoConfig::default()
            },
        )
        .await
        .map_err(ClientError::from)?;

    let Some(account) = response.value else {
        return Ok(None);
    };

    let account = account
        .to_account()
        .ok_or(ClientError::InvalidRpcAccountData { address })?;

    if account.owner != PROGRAM_ID {
        return Err(ClientError::InvalidOwner {
            address,
            actual: account.owner,
            expected: PROGRAM_ID,
        }
        .into());
    }

    let (discriminator, mut payload) = account
        .data
        .split_at_checked(ANCHOR_DISCRIMINATOR_SIZE)
        .ok_or(ClientError::InvalidDiscriminator { address })?;

    if discriminator != T::DISCRIMINATOR {
        return Err(ClientError::InvalidDiscriminator { address }.into());
    }

    T::deserialize(&mut payload)
        .map(Some)
        .map_err(|source| ClientError::InvalidAccountData { address, source })
        .map_err(Into::into)
}

impl LastBuyClient {
    /// Fetch and validate the global configuration account.
    pub async fn global_config(&self) -> SdkResult<GlobalConfig> {
        let global_config = derive_global_config().0;
        read_account(&self.rpc, global_config).await
    }

    /// Fetch the registry entry for a name and symbol, or `None` if the pair
    /// has never been registered. Uses the same validation and PDA as launch.
    pub async fn token_registry(
        &self,
        token_name: &str,
        token_symbol: &str,
    ) -> SdkResult<Option<TokenRegistryEntry>> {
        let metadata_hash = token_metadata::registry_hash(token_name, token_symbol)?;
        let address = derive_token_registry(&metadata_hash).0;
        read_optional_account(&self.rpc, address).await
    }

    /// Fetch and validate a curve account by its mint.
    pub async fn curve(&self, mint: &Pubkey) -> SdkResult<CurveState> {
        let curve = derive_curve(mint).0;
        read_account(&self.rpc, curve).await
    }

    /// Fetch and validate a mint's prize pool account.
    pub async fn prize_pool(&self, mint: &Pubkey) -> SdkResult<PrizePool> {
        let curve = derive_curve(mint).0;
        let prize_pool = derive_prize_pool(&curve).0;
        read_account(&self.rpc, prize_pool).await
    }

    /// Fetch and validate pool creator state derived from a pool creator address.
    pub async fn pool_creator_state(&self, pool_creator: &Pubkey) -> SdkResult<PoolCreatorState> {
        let pool_creator_state = derive_pool_creator_state(pool_creator).0;
        read_account(&self.rpc, pool_creator_state).await
    }
}
