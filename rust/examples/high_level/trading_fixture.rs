//! Shared real-RPC setup for independently reproducible high-level sell examples.

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    constants::SPL_TOKEN_2022_PROGRAM_ID,
    generate_mint_keypair,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
    types::CurveStatus,
};
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use spl_associated_token_account_interface::address::get_associated_token_address_with_program_id;

pub(super) const BUY_LAMPORTS: u64 = 10_000_000;

pub(super) struct TradingFixture {
    pub client: LastBuyClient,
    pub user: Keypair,
    pub mint: Pubkey,
    pub ata: Pubkey,
}

impl TradingFixture {
    pub(super) async fn token_balance(&self) -> ExampleResult<u64> {
        Ok(self
            .client
            .rpc()
            .get_token_account_balance(&self.ata)
            .await?
            .amount
            .parse()?)
    }
}

pub(super) async fn launch_and_buy() -> ExampleResult<TradingFixture> {
    let rpc = rpc_client()?;
    let user = payer()?;
    let mint = generate_mint_keypair();
    let user_key = user.pubkey();
    let mint_key = mint.pubkey();
    let client = LastBuyClient::new(rpc);
    client
        .launch_with_buy(
            &user,
            &mint,
            LaunchInstructionArgs {
                token_name: "High Level Trading Fixture".into(),
                token_symbol: "HLT".into(),
                token_uri: "https://example.invalid/high-level-trading.json".into(),
            },
            BuyExactInstructionArgs {
                sol_in: BUY_LAMPORTS,
                min_tokens_out: 1,
            },
        )
        .await?;
    let ata = get_associated_token_address_with_program_id(
        &user_key,
        &mint_key,
        &SPL_TOKEN_2022_PROGRAM_ID,
    );
    let balance = client.rpc().get_token_account_balance(&ata).await?;
    assert!(balance.amount.parse::<u64>()? > 0);
    let curve = client.curve(&mint_key).await?;
    assert_eq!(
        curve.status,
        CurveStatus::Active,
        "fixture buy must remain below the configured migration threshold"
    );
    Ok(TradingFixture {
        client,
        user,
        mint: mint_key,
        ata,
    })
}
