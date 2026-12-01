use solana_instruction::Instruction;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use spl_associated_token_account_interface::address::get_associated_token_address_with_program_id;
use spl_associated_token_account_interface::instruction::create_associated_token_account_idempotent;
use spl_token_2022_interface::instruction::close_account;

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

    /// Sell a percentage of the current Token-2022 ATA balance, rounded down.
    ///
    /// Percentages must be between 1 and 10,000 basis points.
    /// 
    /// Example: 2550 basis points is 25.5%.
    ///  
    /// A full sale atomically closes the ATA and returns its rent to the user. An empty ATA can be closed when
    /// `min_sol_out` is zero.
    pub async fn sell_percentage(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
        percentage_bps: u16,
        min_sol_out: u64,
    ) -> SdkResult<Signature> {
        if percentage_bps == 0 || percentage_bps > FEE_DENOMINATOR {
            return Err(ClientError::InvalidSellPercentage {
                received: percentage_bps,
                max: FEE_DENOMINATOR,
            }
            .into());
        }

        let user_key = user.try_pubkey().map_err(ClientError::from)?;
        let user_ata = get_associated_token_address_with_program_id(
            &user_key,
            &mint,
            &SPL_TOKEN_2022_PROGRAM_ID,
        );
        let response = self
            .rpc
            .get_token_account_balance(&user_ata)
            .await
            .map_err(ClientError::from)?;
        let amount = response.amount;
        let balance = amount
            .parse::<u64>()
            .map_err(|source| ClientError::InvalidTokenBalance {
                address: user_ata,
                balance: amount,
                source,
            })?;
        let tokens_in = ((u128::from(balance) * u128::from(percentage_bps))
            / u128::from(FEE_DENOMINATOR)) as u64;

        let close_ata = percentage_bps == FEE_DENOMINATOR;
        if tokens_in == 0 && (!close_ata || min_sol_out != 0) {
            return Err(ClientError::ZeroSellAmount.into());
        }

        let mut instructions = Vec::with_capacity(2);
        if tokens_in > 0 {
            instructions.push(
                self.sell_instruction(
                    user_key,
                    mint,
                    SellExactInstructionArgs {
                        tokens_in,
                        min_sol_out,
                    },
                )
                .await?,
            );
        }
        if close_ata {
            instructions.push(
                close_account(
                    &SPL_TOKEN_2022_PROGRAM_ID,
                    &user_ata,
                    &user_key,
                    &user_key,
                    &[],
                )
                .map_err(|source| ClientError::CloseTokenAccount {
                    address: user_ata,
                    source: Box::new(source),
                })?,
            );
        }
        self.submit_instructions(user_key, &instructions, &[user])
            .await
    }

    /// Sell the full Token-2022 ATA balance and close the account to recover its rent.
    /// An existing empty ATA is closed when `min_sol_out` is zero.
    pub async fn sell_all(
        &self,
        user: &(dyn Signer + Sync),
        mint: Pubkey,
        min_sol_out: u64,
    ) -> SdkResult<Signature> {
        self.sell_percentage(user, mint, FEE_DENOMINATOR, min_sol_out)
            .await
    }
}
