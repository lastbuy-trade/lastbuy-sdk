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
    types::FeeConfig,
};

/// Build the idempotent user ATA and exact-SOL buy instructions in order.
pub(super) fn buy_instructions(
    user: Pubkey,
    creator: Pubkey,
    mint: Pubkey,
    fees: &FeeConfig,
    args: BuyExactInstructionArgs,
) -> SdkResult<[Instruction; 2]> {
    let ata =
        create_associated_token_account_idempotent(&user, &user, &mint, &SPL_TOKEN_2022_PROGRAM_ID);
    let buy = BuyExactInstruction::new(
        BuyExactInstructionCtx {
            user,
            creator,
            mint,
            fee_recipient_1: fees.fee_recipient_1,
            fee_recipient_2: fees.fee_recipient_2,
        },
        args,
    )?;
    Ok([ata, buy])
}

impl LastBuyClient {
    async fn sell_instruction(
        &self,
        user: Pubkey,
        mint: Pubkey,
        args: SellExactInstructionArgs,
    ) -> SdkResult<Instruction> {
        let curve = self.curve(&mint).await?;
        let global = self.global_config().await?;
        SellExactInstruction::new(
            SellExactInstructionCtx {
                user,
                creator: curve.creator,
                mint,
                fee_recipient_1: global.fees.fee_recipient_1,
                fee_recipient_2: global.fees.fee_recipient_2,
            },
            args,
        )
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
        let instructions = buy_instructions(user_key, curve.creator, mint, &global.fees, args)?;
        self.submit_instructions(user_key, &instructions, &[user])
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
        let sell = self.sell_instruction(user_key, mint, args).await?;
        self.submit_instructions(user_key, &[sell], &[user]).await
    }
}
