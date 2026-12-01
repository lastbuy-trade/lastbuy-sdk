use solana_instruction::Instruction;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use spl_associated_token_account_interface::instruction::create_associated_token_account_idempotent;

use super::LastBuyClient;
use crate::{
    constants::*,
    error::{ClientError, SdkResult},
    instructions::*,
    pda::{derive_curve, derive_pool_creator},
};

impl LastBuyClient {
    async fn launch_buy_instructions(
        &self,
        user: Pubkey,
        mint: Pubkey,
        launch_args: LaunchInstructionArgs,
        buy_args: BuyExactInstructionArgs,
    ) -> SdkResult<[Instruction; 3]> {
        let global = self.global_config().await?;
        let launch = LaunchInstruction::new(LaunchInstructionCtx { user, mint }, launch_args)?;
        let ata = create_associated_token_account_idempotent(
            &user,
            &user,
            &mint,
            &SPL_TOKEN_2022_PROGRAM_ID,
        );
        let buy = BuyExactInstruction::new(
            BuyExactInstructionCtx {
                user,
                creator: user,
                mint,
                fee_recipient_1: global.fees.fee_recipient_1,
                fee_recipient_2: global.fees.fee_recipient_2,
            },
            buy_args,
        )?;
        Ok([launch, ata, buy])
    }

    /// Launch a mint. `user` is the curve creator and both user and mint must sign.
    /// The mint must satisfy `WSOL_ID < mint`.
    pub async fn launch(
        &self,
        user: &(dyn Signer + Sync),
        mint_signer: &(dyn Signer + Sync),
        args: LaunchInstructionArgs,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let mint = mint_signer.try_pubkey().map_err(ClientError::from)?;
        let ix = LaunchInstruction::new(
            LaunchInstructionCtx {
                user: user_key,
                mint,
            },
            args,
        )?;
        self.processor
            .process(&self.rpc, user_key, &[ix], &[user, mint_signer])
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
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let mint = mint_signer.try_pubkey().map_err(ClientError::from)?;
        let instructions = self
            .launch_buy_instructions(user_key, mint, launch_args, buy_args)
            .await?;
        self.processor
            .process(&self.rpc, user_key, &instructions, &[user, mint_signer])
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
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let mint = mint_signer.try_pubkey().map_err(ClientError::from)?;
        let [launch, ata, buy] = self
            .launch_buy_instructions(user_key, mint, launch_args, buy_args)
            .await?;
        let fund = FundMigrationInstruction::new(FundMigrationInstructionCtx {
            user: user_key,
            mint,
        });
        self.processor
            .process(
                &self.rpc,
                user_key,
                &[launch, ata, buy, fund],
                &[user, mint_signer],
            )
            .await
    }

    /// Buy using exact SOL input and the caller's minimum token output.
    pub async fn buy_exact(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
        args: BuyExactInstructionArgs,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let curve = self.curve(&mint).await?;
        let global = self.global_config().await?;
        let ata = create_associated_token_account_idempotent(
            &user_key,
            &user_key,
            &mint,
            &SPL_TOKEN_2022_PROGRAM_ID,
        );
        let buy = BuyExactInstruction::new(
            BuyExactInstructionCtx {
                user: user_key,
                creator: curve.creator,
                mint,
                fee_recipient_1: global.fees.fee_recipient_1,
                fee_recipient_2: global.fees.fee_recipient_2,
            },
            args,
        )?;
        self.processor
            .process(&self.rpc, user_key, &[ata, buy], &[user])
            .await
    }

    /// Sell using exact token input and the caller's minimum SOL output.
    pub async fn sell_exact(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
        args: SellExactInstructionArgs,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let curve = self.curve(&mint).await?;
        let global = self.global_config().await?;
        let sell = SellExactInstruction::new(
            SellExactInstructionCtx {
                user: user_key,
                creator: curve.creator,
                mint,
                fee_recipient_1: global.fees.fee_recipient_1,
                fee_recipient_2: global.fees.fee_recipient_2,
            },
            args,
        )?;
        self.processor
            .process(&self.rpc, user_key, &[sell], &[user])
            .await
    }

    pub async fn fund_migration(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let ix = FundMigrationInstruction::new(FundMigrationInstructionCtx {
            user: user_key,
            mint,
        });
        self.processor
            .process(&self.rpc, user_key, &[ix], &[user])
            .await
    }

    /// Define the canonical winner if it has not already been defined.
    pub async fn define_winner_idempotent(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let ix = DefineWinnerIdempotentInstruction::new(DefineWinnerIdempotentInstructionCtx {
            user: user_key,
            mint,
        });
        self.processor
            .process(&self.rpc, user_key, &[ix], &[user])
            .await
    }

    /// Define the canonical winner if needed, then claim the prize atomically.
    /// The signer must be eligible to claim. If the claim fails, the definition is rolled back.
    pub async fn define_winner_and_claim_prize_idempotent(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let define = DefineWinnerIdempotentInstruction::new(DefineWinnerIdempotentInstructionCtx {
            user: user_key,
            mint,
        });
        let claim = ClaimPrizeIdempotentInstruction::new(ClaimPrizeIdempotentInstructionCtx {
            user: user_key,
            mint,
        });
        self.processor
            .process(&self.rpc, user_key, &[define, claim], &[user])
            .await
    }

    /// Claim the prize if it has not already been claimed.
    pub async fn claim_prize_idempotent(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let ix = ClaimPrizeIdempotentInstruction::new(ClaimPrizeIdempotentInstructionCtx {
            user: user_key,
            mint,
        });
        self.processor
            .process(&self.rpc, user_key, &[ix], &[user])
            .await
    }

    /// Claim creator fees. The signer must be the curve's migration funder.
    pub async fn claim_creator_fee(
        &self,
        migration_funder: &(dyn Signer + Sync),
        mint: Pubkey,
    ) -> SdkResult<Signature> {
        let user = migration_funder.try_pubkey().map_err(ClientError::from)?;
        let global = self.global_config().await?;
        let ix = ClaimCreatorFeeInstruction::new(ClaimCreatorFeeInstructionCtx {
            user,
            mint,
            raydium_amm_config: global.raydium.raydium_amm_config,
            raydium_cpmm_program: global.raydium.raydium_cpmm_program,
            raydium_lock_program: global.raydium.raydium_lock_program,
            fee_recipient_1: global.fees.fee_recipient_1,
            fee_recipient_2: global.fees.fee_recipient_2,
        });
        self.processor
            .process(&self.rpc, user, &[ix], &[migration_funder])
            .await
    }

    /// Prepare migration immediately before migration in the same V1 transaction.
    pub async fn migrate(
        &self, 
        user: &(dyn Signer + Sync), 
        mint: Pubkey
    ) -> SdkResult<Signature> {
        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let curve_key = derive_curve(&mint).0;
        let curve = self.curve(&mint).await?;
        let global = self.global_config().await?;
        let pool_creator = derive_pool_creator(&curve.migration_funder, &curve_key).0;
        let ata_wsol = create_associated_token_account_idempotent(
            &user_key,
            &pool_creator,
            &WSOL_ID,
            &SPL_TOKEN_PROGRAM_ID,
        );
        let ata_mint = create_associated_token_account_idempotent(
            &user_key,
            &pool_creator,
            &mint,
            &SPL_TOKEN_2022_PROGRAM_ID,
        );
        let prepare = PrepareMigrationInstruction::new(PrepareMigrationInstructionCtx {
            user: user_key,
            migration_funder: curve.migration_funder,
            creator: curve.creator,
            mint,
            fee_recipient_1: global.fees.fee_recipient_1,
            fee_recipient_2: global.fees.fee_recipient_2,
        });
        let migrate = MigrateInstruction::new(MigrateInstructionCtx {
            user: user_key,
            migration_funder: curve.migration_funder,
            mint,
            raydium_amm_config: global.raydium.raydium_amm_config,
            raydium_fee_account: global.raydium.raydium_fee_account,
            raydium_cpmm_program: global.raydium.raydium_cpmm_program,
            raydium_lock_program: global.raydium.raydium_lock_program,
        });
        self.processor
            .process(
                &self.rpc,
                user_key,
                &[ata_wsol, ata_mint, prepare, migrate],
                &[user],
            )
            .await
    }
}
