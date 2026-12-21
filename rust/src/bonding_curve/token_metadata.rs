//! Validate display metadata and compute the registry hash of a normalized name and symbol.

use icu_properties::{
    CodePointMapData, CodePointSetData,
    props::{DefaultIgnorableCodePoint, GeneralCategory, GeneralCategoryGroup, Script},
};
use solana_sha256_hasher::hashv;

use crate::{
    constants::{MAX_TOKEN_NAME_LEN, MAX_TOKEN_SYMBOL_LEN, MAX_TOKEN_URI_LEN},
    error::{SdkResult, TokenMetadataError},
};

/// Check the name, symbol and URI against the program's metadata rules.
pub fn validate(token_name: &str, token_symbol: &str, token_uri: &str) -> SdkResult<()> {
    normalize_name_and_symbol(token_name, token_symbol)?;
    validate_uri(token_uri)
}

/// Check the URI's UTF-8 byte length. The program accepts arbitrary URI contents.
pub fn validate_uri(token_uri: &str) -> SdkResult<()> {
    if token_uri.len() > MAX_TOKEN_URI_LEN {
        return Err(TokenMetadataError::MetadataTooLong.into());
    }
    Ok(())
}

/// Validate the display name and symbol and return their SHA-256 registry seed.
/// Each normalized UTF-8 field is prefixed by its little-endian u32 byte length.
pub fn registry_hash(token_name: &str, token_symbol: &str) -> SdkResult<[u8; 32]> {
    let (name, symbol) = normalize_name_and_symbol(token_name, token_symbol)?;
    Ok(hashv(&[
        &(name.len() as u32).to_le_bytes(),
        name.as_bytes(),
        &(symbol.len() as u32).to_le_bytes(),
        symbol.as_bytes(),
    ])
    .to_bytes())
}

/// Validate the original UTF-8 byte lengths and return the normalized (name, symbol).
/// The name is trimmed with whitespace collapsed. Both fields are uppercased.
pub fn normalize_name_and_symbol(
    token_name: &str,
    token_symbol: &str,
) -> SdkResult<(String, String)> {
    if token_name.len() > MAX_TOKEN_NAME_LEN || token_symbol.len() > MAX_TOKEN_SYMBOL_LEN {
        return Err(TokenMetadataError::MetadataTooLong.into());
    }

    let symbol = normalize_symbol(token_symbol)?;
    let name = normalize_name(token_name)?;
    Ok((name, symbol))
}

fn normalize_symbol(symbol: &str) -> Result<String, TokenMetadataError> {
    if symbol.is_empty() {
        return Err(TokenMetadataError::InvalidTokenSymbol);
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
            return Err(TokenMetadataError::InvalidTokenSymbol);
        }
        script = Some(current);
    }
    Ok(symbol.to_uppercase())
}

fn normalize_name(name: &str) -> Result<String, TokenMetadataError> {
    let mut normalized = String::with_capacity(name.len());
    let mut space_pending = false;
    for ch in name.chars() {
        // Check before collapsing whitespace so tabs and line breaks stay invalid.
        if is_forbidden_name_char(ch) {
            return Err(TokenMetadataError::InvalidTokenName);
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
        return Err(TokenMetadataError::InvalidTokenName);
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
