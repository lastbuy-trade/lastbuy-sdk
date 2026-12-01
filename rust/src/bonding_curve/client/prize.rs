use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;

use super::LastBuyClient;
use crate::{
    error::{ClientError, SdkResult},
    instructions::*,
};

impl LastBuyClient {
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
        self.submit_instructions(user_key, &[ix], &[user]).await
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
        self.submit_instructions(user_key, &[define, claim], &[user])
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
        self.submit_instructions(user_key, &[ix], &[user]).await
    }
}
