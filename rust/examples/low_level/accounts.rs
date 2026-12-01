use borsh::BorshDeserialize;
use lastbuy_sdk::{Discriminator, accounts::*, constants::*, pda::*};
use solana_pubkey::Pubkey;
use solana_rpc_client::nonblocking::rpc_client::RpcClient;

pub fn decode_account<T: BorshDeserialize + Discriminator>(
    data: &[u8],
) -> Result<T, Box<dyn std::error::Error>> {
    let (discriminator, mut payload) = data
        .split_at_checked(ANCHOR_DISCRIMINATOR_SIZE)
        .ok_or("account data is shorter than its discriminator")?;
    if discriminator != T::DISCRIMINATOR {
        return Err("account discriminator does not match the requested type".into());
    }
    Ok(T::deserialize(&mut payload)?)
}

pub async fn fetch_account_data(
    rpc: &RpcClient,
    pubkey: &Pubkey,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let response = rpc
        .get_account_with_commitment(pubkey, rpc.commitment())
        .await?;
    let account = response
        .value
        .ok_or_else(|| format!("Account not found: {pubkey}"))?;
    if account.owner != PROGRAM_ID {
        return Err(format!("Account {pubkey} is not owned by the LastBuy program").into());
    }
    Ok(account.data)
}

pub async fn fetch_global_config(
    rpc: &RpcClient,
) -> Result<GlobalConfig, Box<dyn std::error::Error>> {
    let data = fetch_account_data(rpc, &derive_global_config().0).await?;
    decode_account(&data)
}

pub async fn fetch_curve(
    rpc: &RpcClient,
    curve: &Pubkey,
) -> Result<CurveState, Box<dyn std::error::Error>> {
    let data = fetch_account_data(rpc, curve).await?;
    decode_account(&data)
}
