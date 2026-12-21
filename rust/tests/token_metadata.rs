#![cfg(feature = "token-metadata")]

use lastbuy_sdk::{
    MAX_TOKEN_NAME_LEN, MAX_TOKEN_SYMBOL_LEN, MAX_TOKEN_URI_LEN,
    error::{SdkError, TokenMetadataError},
    token_metadata::{normalize_name_and_symbol, registry_hash, validate},
};

#[test]
fn normalizes_display_fields_for_comparison() {
    let (name, symbol) = normalize_name_and_symbol("  Луна\u{a0}  🐕 ", "straße").unwrap();
    assert_eq!(name, "ЛУНА 🐕");
    assert_eq!(symbol, "STRASSE");
}

#[test]
fn registry_hash_preserves_field_boundaries_and_scripts() {
    let hash = |name, symbol| registry_hash(name, symbol).unwrap();
    assert_eq!(
        hash("  Demo  Token ", "straße"),
        hash("DEMO TOKEN", "STRASSE")
    );
    assert_ne!(hash("AB", "C"), hash("A", "BC"));
    assert_ne!(hash("AB", "C"), hash("A B", "C"));
    assert_ne!(hash("Pepe", "PEPE"), hash("Pepe", "РЕРЕ"));
    assert!(matches!(
        registry_hash("Pepe", "PЕPЕ"),
        Err(SdkError::TokenMetadata(
            TokenMetadataError::InvalidTokenSymbol
        ))
    ));
}

#[test]
fn validates_all_three_fields_without_deriving_a_pda() {
    let uri = "é".repeat(MAX_TOKEN_URI_LEN / "é".len());
    assert!(validate("Луна", "DOG", &uri).is_ok());
    assert!(matches!(
        validate("Луна", "DOG", &format!("{uri}x")),
        Err(SdkError::TokenMetadata(TokenMetadataError::MetadataTooLong))
    ));
    assert!(matches!(
        validate(" ", "DOG", &uri),
        Err(SdkError::TokenMetadata(
            TokenMetadataError::InvalidTokenName
        ))
    ));
    assert!(matches!(
        validate("Луна", "$DOG", &uri),
        Err(SdkError::TokenMetadata(
            TokenMetadataError::InvalidTokenSymbol
        ))
    ));
}

#[test]
fn accepts_digits_and_letters_from_supported_scripts() {
    for symbol in ["0ё7ж", "Київ", "猫咪", "𠀀", "123", "café"] {
        assert!(
            normalize_name_and_symbol("Test", symbol).is_ok(),
            "{symbol}"
        );
    }
}

#[test]
fn rejects_blank_control_and_invisible_name_characters() {
    for name in [
        "",
        "  \u{a0} ",
        "A\tB",
        "A\n",
        "A\0",
        "\u{ad}A",
        "A\u{200b}B",
        "A\u{2028}",
        "A\u{2029}",
        "A\u{202e}",
        "A\u{fe0f}",
        "\u{feff}A",
        "A\u{2800}",
    ] {
        assert!(
            matches!(
                normalize_name_and_symbol(name, "A"),
                Err(SdkError::TokenMetadata(
                    TokenMetadataError::InvalidTokenName
                ))
            ),
            "{name:?}"
        );
    }
}

#[test]
fn rejects_mixed_scripts_and_non_letters_except_ascii_digits() {
    for symbol in [
        "",
        " ",
        " DOG",
        "DO G",
        "$DOG",
        "PЕPЕ",
        "A1Я",
        "Кот猫",
        "猫2A",
        "ΑΒ",
        "犬あ",
        "猫。",
        "猫🐱",
        "猫１",
        "٢",
        "A\u{301}",
        "A\u{200b}",
        "猫\u{fe0f}",
        "A\0",
    ] {
        assert!(
            matches!(
                normalize_name_and_symbol("Dog", symbol),
                Err(SdkError::TokenMetadata(
                    TokenMetadataError::InvalidTokenSymbol
                ))
            ),
            "{symbol:?}"
        );
    }
}

#[test]
fn limits_apply_to_utf8_bytes_before_normalization() {
    let name = "🐕".repeat(MAX_TOKEN_NAME_LEN / "🐕".len());
    let symbol = "猫猫猫猫猫猫12";
    assert_eq!(symbol.len(), MAX_TOKEN_SYMBOL_LEN);
    assert!(normalize_name_and_symbol(&name, symbol).is_ok());
    // Uppercasing expands ǰ into J and a combining caron, beyond the input limit.
    let expanding = "ǰ".repeat(MAX_TOKEN_SYMBOL_LEN / "ǰ".len());
    assert!(expanding.to_uppercase().len() > MAX_TOKEN_SYMBOL_LEN);
    assert!(normalize_name_and_symbol(&name, &expanding).is_ok());
    for (name, symbol) in [(format!("{name} "), symbol), (name, "猫猫猫猫猫猫猫")] {
        assert!(matches!(
            normalize_name_and_symbol(&name, symbol),
            Err(SdkError::TokenMetadata(TokenMetadataError::MetadataTooLong))
        ));
    }
}
