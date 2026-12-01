use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;

use super::{LastBuyClient, generated_mint::generate_mint_keypair, trade::buy_instructions};
use crate::{
    error::{ClientError, SdkResult},
    instructions::*,
};

/// Selects the atomic operations to perform when launching a mint.
pub enum LaunchMode {
    /// Launch the mint.
    Plain,
    /// Launch the mint and make an initial exact-SOL buy atomically.
    WithBuy(BuyExactInstructionArgs),
    /// Launch, make an initial buy, and fund migration atomically.
    WithBuyAndFundMigration(BuyExactInstructionArgs),
}

impl LastBuyClient {
    async fn launch_in_mode(
        &self,
        user_key: Pubkey,
        mint: Pubkey,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        launch_args: LaunchInstructionArgs,
        mode: LaunchMode,
    ) -> SdkResult<Signature> {
        let launch = LaunchInstruction::new(
            LaunchInstructionCtx {
                user: user_key,
                mint,
            },
            launch_args,
        )?;
        let mut instructions = vec![launch];

        let (buy_args, fund_migration) = match mode {
            LaunchMode::Plain => (None, false),
            LaunchMode::WithBuy(args) => (Some(args), false),
            LaunchMode::WithBuyAndFundMigration(args) => (Some(args), true),
        };
        if let Some(buy_args) = buy_args {
            let global = self.global_config().await?;
            instructions.extend(buy_instructions(
                user_key,
                user_key,
                mint,
                &global.fees,
                buy_args,
            )?);
        }
        if fund_migration {
            instructions.push(FundMigrationInstruction::new(FundMigrationInstructionCtx {
                user: user_key,
                mint,
            }));
        }

        self.submit_instructions(user_key, &instructions, &[user, mint_signer])
            .await
    }

    async fn launch_with_signers(
        &self,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        launch_args: LaunchInstructionArgs,
        mode: LaunchMode,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let mint = mint_signer.try_pubkey().map_err(ClientError::from)?;
        self.launch_in_mode(user_key, mint, user, mint_signer, launch_args, mode)
            .await
    }

    /// Launch a mint. `user` is the curve creator and both user and mint must sign.
    /// The mint must satisfy `WSOL_ID < mint`.
    pub async fn launch(
        &self,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        args: LaunchInstructionArgs,
    ) -> SdkResult<Signature> {
        self.launch_with_signers(user, mint_signer, args, LaunchMode::Plain)
            .await
    }

    /// Launch and make the initial exact-SOL buy atomically.
    pub async fn launch_with_buy(
        &self,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        launch_args: LaunchInstructionArgs,
        buy_args: BuyExactInstructionArgs,
    ) -> SdkResult<Signature> {
        self.launch_with_signers(
            user,
            mint_signer,
            launch_args,
            LaunchMode::WithBuy(buy_args),
        )
        .await
    }

    /// Launch, make the initial buy, and fund migration atomically.
    pub async fn launch_with_buy_and_fund_migration(
        &self,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        launch_args: LaunchInstructionArgs,
        buy_args: BuyExactInstructionArgs,
    ) -> SdkResult<Signature> {
        self.launch_with_signers(
            user,
            mint_signer,
            launch_args,
            LaunchMode::WithBuyAndFundMigration(buy_args),
        )
        .await
    }

    /// Generate a qualifying mint locally and launch it in one V1 transaction.
    pub async fn launch_with_generated_mint(
        &self,
        user: &(dyn Signer + Sync),
        launch_args: LaunchInstructionArgs,
        mode: LaunchMode,
    ) -> SdkResult<Signature> {
        let mint_signer = generate_mint_keypair();
        let mint = mint_signer.pubkey();
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        self.launch_in_mode(
            user_key, 
            mint, 
            user, 
            &mint_signer, 
            launch_args, 
            mode
        )
        .await
    }
}
