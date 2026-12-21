#[cfg(feature = "pda")]
mod pda {
    use lastbuy_sdk::{
        LaunchValidationError, MAX_TOKEN_NAME_LEN, MAX_TOKEN_SYMBOL_LEN, SdkError,
        derive_token_registry, token_registry_metadata_hash,
    };
    use solana_pubkey::pubkey;

    #[test]
    fn matches_program_unicode_vectors() {
        let name = "  Луна\u{a0}  🐕 ";
        let vectors = [
            (
                "dOg42",
                "DOG42",
                pubkey!("JA6Y55jptHZAMhSGe5Kx66QCjku7FiaLQBL3hAaHrkKM"),
            ),
            (
                "ёж42",
                "ЁЖ42",
                pubkey!("FZTkWGZd8v6GYrrkX3pAZZFVXjQqh3GqLGUA8trozks3"),
            ),
            (
                "小狗42",
                "小狗42",
                pubkey!("4oiz467BLmE6odAv5tdTZyvVTceYiBcJ4VpkL87oib1Q"),
            ),
            (
                "straße",
                "STRASSE",
                pubkey!("2VfgyYeAVpvXBcW3mQbk7F7k7oCSapGLuyMUciDJ8saX"),
            ),
        ];
        for (symbol, uppercase, expected) in vectors {
            let derived = derive_token_registry(name, symbol).unwrap();
            assert_eq!(derived.0, expected);
            assert_eq!(
                derived,
                derive_token_registry("ЛУНА 🐕", uppercase).unwrap()
            );
        }
        assert_eq!(derive_token_registry(name, "dOg42").unwrap().1, 253);
    }

    #[test]
    fn distinguishes_fields_and_scripts() {
        let hash = |name, symbol| token_registry_metadata_hash(name, symbol).unwrap();
        assert_ne!(hash("AB", "C"), hash("A", "BC"));
        assert_ne!(hash("AB", "C"), hash("A B", "C"));
        assert_ne!(hash("Pepe", "PEPE"), hash("Pepe", "РЕРЕ"));
        for symbol in ["0ё7ж", "Київ", "猫咪", "𠀀", "123", "café"] {
            assert!(derive_token_registry("Test", symbol).is_ok(), "{symbol}");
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
                    derive_token_registry(name, "A"),
                    Err(SdkError::LaunchValidation(
                        LaunchValidationError::InvalidTokenName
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
                    derive_token_registry("Dog", symbol),
                    Err(SdkError::LaunchValidation(
                        LaunchValidationError::InvalidTokenSymbol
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
        assert!(derive_token_registry(&name, symbol).is_ok());
        // Uppercasing expands ǰ into J and a combining caron, beyond the input limit.
        let expanding = "ǰ".repeat(MAX_TOKEN_SYMBOL_LEN / "ǰ".len());
        assert!(expanding.to_uppercase().len() > MAX_TOKEN_SYMBOL_LEN);
        assert!(derive_token_registry(&name, &expanding).is_ok());
        for (name, symbol) in [(format!("{name} "), symbol), (name, "猫猫猫猫猫猫猫")] {
            assert!(matches!(
                derive_token_registry(&name, symbol),
                Err(SdkError::LaunchValidation(
                    LaunchValidationError::MetadataTooLong
                ))
            ));
        }
    }
}
