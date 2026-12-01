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
        self.submit_instructions(user_key, &[ix], &[user]).await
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
        self.submit_instructions(user, &[ix], &[migration_funder])
            .await
    }

    /// Prepare migration immediately before migration in the same V1 transaction.
    pub async fn migrate(&self, user: &(dyn Signer + Sync), mint: Pubkey) -> SdkResult<Signature> {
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
        self.submit_instructions(user_key, &[ata_wsol, ata_mint, prepare, migrate], &[user])
            .await
    }
}
