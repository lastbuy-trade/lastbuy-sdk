use borsh::{BorshDeserialize, BorshSerialize};
use solana_pubkey::Pubkey;

use crate::{
    constants::{
        ANCHOR_DISCRIMINATOR_SIZE, TOKEN_REGISTRY_COOLDOWN_SECS, TOKEN_REGISTRY_ENTRY_DISCRIMINATOR,
    },
    extentions::Discriminator,
};

/// Permanent record for a normalized token name and symbol.
#[derive(BorshDeserialize, BorshSerialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct TokenRegistryEntry {
    /// Mint from the first successful launch of this pair.
    pub origin_mint: Pubkey,
    /// Unix timestamp of the first launch, in seconds.
    pub created_at: i64,
    /// Unix timestamp of the most recent successful launch, in seconds.
    pub last_created_at: i64,
}

impl Discriminator for TokenRegistryEntry {
    const DISCRIMINATOR: [u8; ANCHOR_DISCRIMINATOR_SIZE] = TOKEN_REGISTRY_ENTRY_DISCRIMINATOR;
}

impl TokenRegistryEntry {
    /// Returns true if the entry is uninitialized or the cooldown has elapsed
    /// at the given Unix timestamp in seconds.
    pub fn can_launch_at(&self, now: i64) -> bool {
        self.origin_mint == Pubkey::default()
            || now.saturating_sub(self.last_created_at) >= TOKEN_REGISTRY_COOLDOWN_SECS
    }
}
