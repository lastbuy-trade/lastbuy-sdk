use crate::constants::*;

use solana_pubkey::Pubkey;

pub use token_registry::{derive_token_registry, token_registry_metadata_hash};

/// Helper function, derives addresses using [`crate::constants::PROGRAM_ID`].
pub fn find_this_pda(seeds: &[&[u8]]) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        seeds, 
        &PROGRAM_ID
    )
}

pub fn derive_global_config() -> (Pubkey, u8) {
    find_this_pda(&[GLOBAL_CONFIG_SEED.as_ref()])
}

pub fn derive_curve(mint: &Pubkey) -> (Pubkey, u8) {
    find_this_pda(
        &[
            CURVE_SEED.as_ref(),
            mint.as_ref()
        ]
    )
}

pub fn derive_prize_pool(curve: &Pubkey) -> (Pubkey, u8) {
    find_this_pda(
        &[
            PRIZE_POOL_SEED.as_ref(),
            curve.as_ref()
        ]
    )
}

pub fn derive_mint_authority() -> (Pubkey, u8) {
    find_this_pda(&[MINT_AUTHORITY_SEED.as_ref()])
}

pub fn derive_pool_creator(
    migration_funder: &Pubkey, 
    curve: &Pubkey
) -> (Pubkey, u8) {
    find_this_pda(
        &[
            POOL_CREATOR_SEED.as_ref(),
            migration_funder.as_ref(),
            curve.as_ref()
        ]
    )
}

pub fn derive_pool_creator_state(pool_creator: &Pubkey) -> (Pubkey, u8) {
    find_this_pda(
        &[
            POOL_CREATOR_STATE_SEED.as_ref(),
            pool_creator.as_ref()
        ]
    )
}

/// Non-canonical Raydium pool_state: a lastbuy PDA that signs Raydium `initialize`
pub fn derive_pool_state(curve: &Pubkey) -> (Pubkey, u8) {
    find_this_pda(
        &[
            POOL_STATE_SEED.as_ref(),
            curve.as_ref()
        ]
    )
}

/// Mint of the Burn & Earn fee NFT: a lastbuy PDA that signs `lock_cp_liquidity`
pub fn derive_nft_mint(curve: &Pubkey) -> (Pubkey, u8) {
    find_this_pda(
        &[
            NFT_MINT_SEED.as_ref(),
            curve.as_ref()
        ]
    )
}

pub fn derive_event_authority() -> (Pubkey, u8) {
    find_this_pda(
        &[
            EVENT_AUTHORITY_SEED.as_ref()
        ]
    )
}

pub fn derive_program_data() -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            PROGRAM_ID.as_ref()
        ], 
        &UPGRADEABLE_LOADER_PROGRAM_ID
    )
}

/// `program_id` - raydium cpmm program id (differs with cluster)
pub fn derive_raydium_cpmm_authority(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_CPMM_AUTH_SEED.as_ref()
        ], 
        program_id
    )
}

/// `program_id` - raydium lock lp program id (differs with cluster)
pub fn derive_raydium_lock_authority(program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_LOCK_AUTH_SEED.as_ref()
        ], 
        program_id
    )
}

/// `program_id` - raydium cpmm program id (differs with cluster)
pub fn derive_raydium_cpmm_lp_mint(
    program_id: &Pubkey,
    pool_state: &Pubkey
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_CPMM_POOL_LP_MINT_SEED.as_ref(),
            pool_state.as_ref()
        ], 
        program_id
    )
}

/// `program_id` - raydium cpmm program id (differs with cluster)
pub fn derive_raydium_cpmm_vault(
    program_id: &Pubkey,
    pool_state: &Pubkey,
    mint: &Pubkey
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_CPMM_POOL_VAULT_SEED.as_ref(),
            pool_state.as_ref(),
            mint.as_ref()
        ], 
        program_id
    )
}

/// `program_id` - raydium cpmm program id (differs with cluster)
pub fn derive_raydium_cpmm_observation(
    program_id: &Pubkey,
    pool_state: &Pubkey
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_CPMM_OBSERVATION_SEED.as_ref(),
            pool_state.as_ref(),
        ], 
        program_id
    )
}

/// `program_id` - raydium lock lp program id (differs with cluster)
/// 
/// `nft_mint` - can be derived from `derive_nft_mint(curve)`
pub fn derive_raydium_lock_liquidity(
    program_id: &Pubkey,
    nft_mint: &Pubkey
) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            RAYDIUM_LOCK_LIQUIDITY_SEED.as_ref(),
            nft_mint.as_ref()
        ], 
        program_id
    )
}

pub fn derive_mpl_token_metadata(nft_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[
            MPL_TOKEN_METADATA_SEED.as_ref(),
            METADATA_PROGRAM_ID.as_ref(),
            nft_mint.as_ref()
        ], 
        &METADATA_PROGRAM_ID
    )
}

pub mod token_registry {
    use icu_properties::{
        CodePointMapData, CodePointSetData,
        props::{DefaultIgnorableCodePoint, GeneralCategory, GeneralCategoryGroup, Script},
    };
    use solana_sha256_hasher::hashv;

    use super::*;
    use crate::error::{LaunchValidationError, SdkResult};

    /// Derive the registry PDA from the original display name and symbol.
    pub fn derive_token_registry(token_name: &str, token_symbol: &str) -> SdkResult<(Pubkey, u8)> {
        let hash = token_registry_metadata_hash(token_name, token_symbol)?;
        Ok(find_this_pda(&[TOKEN_REGISTRY_SEED.as_bytes(), &hash]))
    }

    /// Validate the original UTF-8 bytes and hash the normalized pair for the registry.
    /// Each normalized field is prefixed by its little-endian u32 byte length.
    pub fn token_registry_metadata_hash(token_name: &str, token_symbol: &str) -> SdkResult<[u8; 32]> {
        if token_name.len() > MAX_TOKEN_NAME_LEN || token_symbol.len() > MAX_TOKEN_SYMBOL_LEN {
            return Err(LaunchValidationError::MetadataTooLong.into());
        }

        let symbol = normalize_symbol(token_symbol)?;
        let name = normalize_name(token_name)?;
        Ok(hashv(&[
            &(name.len() as u32).to_le_bytes(),
            name.as_bytes(),
            &(symbol.len() as u32).to_le_bytes(),
            symbol.as_bytes(),
        ])
        .to_bytes())
    }

    fn normalize_symbol(symbol: &str) -> Result<String, LaunchValidationError> {
        if symbol.is_empty() {
            return Err(LaunchValidationError::InvalidTokenSymbol);
        }

        let scripts = CodePointMapData::<Script>::new();
        let categories = CodePointMapData::<GeneralCategory>::new();
        let mut script = None;
        for ch in symbol.chars() {
            if ch.is_ascii_digit() {
                continue;
            }
            let current = scripts.get(ch);
            let category = categories.get(ch);
            let is_letter = GeneralCategoryGroup::CasedLetter.contains(category)
                || category == GeneralCategory::OtherLetter;
            if !is_letter
                || !matches!(current, Script::Latin | Script::Cyrillic | Script::Han)
                || script.is_some_and(|previous| previous != current)
            {
                return Err(LaunchValidationError::InvalidTokenSymbol);
            }
            script = Some(current);
        }
        Ok(symbol.to_uppercase())
    }

    fn normalize_name(name: &str) -> Result<String, LaunchValidationError> {
        let mut normalized = String::with_capacity(name.len());
        let mut space_pending = false;
        for ch in name.chars() {
            // Check before collapsing whitespace so tabs and line breaks stay invalid.
            if is_forbidden_name_char(ch) {
                return Err(LaunchValidationError::InvalidTokenName);
            }
            if ch.is_whitespace() {
                space_pending = !normalized.is_empty();
                continue;
            }
            if space_pending {
                normalized.push(' ');
                space_pending = false;
            }
            normalized.extend(ch.to_uppercase());
        }
        if normalized.is_empty() {
            return Err(LaunchValidationError::InvalidTokenName);
        }
        Ok(normalized)
    }

    fn is_forbidden_name_char(ch: char) -> bool {
        if ch.is_ascii() {
            return ch.is_ascii_control();
        }
        matches!(
            CodePointMapData::<GeneralCategory>::new().get(ch),
            GeneralCategory::Control
                | GeneralCategory::Format
                | GeneralCategory::LineSeparator
                | GeneralCategory::ParagraphSeparator
        ) || CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(ch)
            || ch == '\u{2800}' // Braille blank
    }
}
