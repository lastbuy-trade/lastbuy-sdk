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

#[cfg(feature = "instructions")]
mod launch {
    use lastbuy_sdk::{
        ANCHOR_DISCRIMINATOR_SIZE, AccountCounts, LaunchInstruction, LaunchInstructionArgs,
        LaunchInstructionCtx, LaunchValidationError, MAX_TOKEN_URI_LEN, PROGRAM_ID,
        SYSTEM_PROGRAM_ID, SdkError, SdkResult, derive_event_authority, launch_size,
    };
    use solana_instruction::{AccountMeta, Instruction};
    use solana_pubkey::{Pubkey, pubkey};

    fn build(name: &str, symbol: &str, uri: &str) -> SdkResult<Instruction> {
        LaunchInstruction::new(
            LaunchInstructionCtx {
                user: Pubkey::new_unique(),
                mint: Pubkey::new_unique(),
            },
            LaunchInstructionArgs {
                token_name: name.into(),
                token_symbol: symbol.into(),
                token_uri: uri.into(),
            },
        )
    }

    #[test]
    fn inserts_writable_registry_before_event_accounts_and_keeps_display_metadata() {
        let name = "  Луна\u{a0}  🐕 ";
        let symbol = "dOg42";
        let uri = "https://example.com";
        let ix = build(name, symbol, uri).unwrap();
        let registry = pubkey!("JA6Y55jptHZAMhSGe5Kx66QCjku7FiaLQBL3hAaHrkKM");
        assert_eq!(ix.program_id, PROGRAM_ID);
        assert_eq!(LaunchInstruction::TOTAL_ACCOUNTS, 13);
        assert_eq!(ix.accounts.len(), LaunchInstruction::TOTAL_ACCOUNTS);
        assert_eq!(
            ix.accounts[9..],
            [
                AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
                AccountMeta::new(registry, false),
                AccountMeta::new_readonly(derive_event_authority().0, false),
                AccountMeta::new_readonly(PROGRAM_ID, false),
            ]
        );
        let copy = build("ЛУНА 🐕", "DOG42", "different URI").unwrap();
        assert_eq!(ix.accounts[10], copy.accounts[10]);
        assert_eq!(ix.data.len(), launch_size(name, symbol, uri));
        let (discriminator, payload) = ix.data.split_at(ANCHOR_DISCRIMINATOR_SIZE);
        assert_eq!(discriminator, [153, 241, 93, 225, 22, 69, 74, 61]);
        assert_eq!(payload, borsh::to_vec(&(name, symbol, uri)).unwrap());
    }

    #[test]
    fn validates_launch_metadata_in_bytes() {
        let uri = "é".repeat(MAX_TOKEN_URI_LEN / "é".len());
        assert!(build("Луна", "123", &uri).is_ok());
        assert!(matches!(
            build("Луна", "123", &format!("{uri}x")),
            Err(SdkError::LaunchValidation(
                LaunchValidationError::MetadataTooLong
            ))
        ));
        assert!(matches!(
            build("A\u{200b}", "DOG", &uri),
            Err(SdkError::LaunchValidation(
                LaunchValidationError::InvalidTokenName
            ))
        ));
        assert!(matches!(
            build("Dog", "DОG", &uri),
            Err(SdkError::LaunchValidation(
                LaunchValidationError::InvalidTokenSymbol
            ))
        ));
    }
}

#[cfg(feature = "accounts")]
mod accounts {
    use lastbuy_sdk::{Discriminator, TOKEN_REGISTRY_COOLDOWN_SECS, TokenRegistryEntry};
    use solana_pubkey::Pubkey;

    #[test]
    fn registry_layout_and_cooldown_follow_the_latest_launch() {
        assert_eq!(
            TokenRegistryEntry::DISCRIMINATOR,
            [197, 52, 73, 21, 191, 239, 42, 134]
        );
        let origin_mint = Pubkey::new_unique();
        let day = 86_400;
        assert_eq!(TOKEN_REGISTRY_COOLDOWN_SECS, day);
        let entry = TokenRegistryEntry {
            origin_mint,
            created_at: 0,
            last_created_at: day,
        };
        assert_eq!(
            borsh::to_vec(&entry).unwrap(),
            borsh::to_vec(&(origin_mint, 0_i64, day)).unwrap()
        );
        assert!(TokenRegistryEntry::default().can_launch_at(0));
        for now in [i64::MIN, day - 1, day, 2 * day - 1] {
            assert!(!entry.can_launch_at(now));
        }
        assert!(entry.can_launch_at(2 * day));
        assert!(entry.can_launch_at(2 * day + 1));
    }
}

#[cfg(feature = "client")]
mod client {
    use lastbuy_sdk::{
        ClientError, LastBuyClient, PROGRAM_ID, SdkError, TokenRegistryEntry, derive_global_config,
        derive_token_registry,
    };
    use serde_json::{Value, json};
    use solana_pubkey::Pubkey;
    use solana_rpc_client::{api::request::RpcRequest, nonblocking::rpc_client::RpcClient};

    fn client(value: Value) -> LastBuyClient {
        let response = json!({"context": {"slot": 1}, "value": value});
        LastBuyClient::new(RpcClient::new_mock_with_mocks(
            "succeeds".into(),
            [(RpcRequest::GetAccountInfo, response)].into(),
        ))
    }

    #[tokio::test]
    async fn only_missing_registry_is_optional() {
        assert_eq!(
            client(Value::Null)
                .token_registry("Dog", "DOG")
                .await
                .unwrap(),
            None
        );
        assert!(matches!(
            client(Value::Null).global_config().await,
            Err(SdkError::Client(ClientError::AccountNotFound { address }))
                if address == derive_global_config().0
        ));
    }

    #[tokio::test]
    async fn reads_registry_and_checks_owner_and_discriminator() {
        // Anchor discriminator, [42; 32] mint, and signed timestamps -7 and 123456.
        let mut account = json!({
            "data": ["xTRJFb/vKoYqKioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKvn/////////QOIBAAAAAAA=", "base64"],
            "owner": PROGRAM_ID.to_string(),
            "lamports": 1,
            "executable": false,
            "rentEpoch": 0
        });
        let entry = client(account.clone())
            .token_registry("Dog", "DOG")
            .await
            .unwrap();
        assert_eq!(
            entry,
            Some(TokenRegistryEntry {
                origin_mint: Pubkey::from([42; 32]),
                created_at: -7,
                last_created_at: 123_456,
            })
        );
        let expected = derive_token_registry("Dog", "DOG").unwrap().0;
        account["owner"] = json!(Pubkey::default().to_string());
        assert!(matches!(
            client(account.clone()).token_registry(" dog ", "dog").await,
            Err(SdkError::Client(ClientError::InvalidOwner { address, .. })) if address == expected
        ));
        account["owner"] = json!(PROGRAM_ID.to_string());
        account["data"][0] = json!("AAAAAAAAAAA=");
        assert!(matches!(
            client(account.clone()).token_registry("Dog", "DOG").await,
            Err(SdkError::Client(ClientError::InvalidDiscriminator { address })) if address == expected
        ));
        account["data"][0] = json!("xTRJFb/vKoY=");
        assert!(matches!(
            client(account).token_registry("Dog", "DOG").await,
            Err(SdkError::Client(ClientError::InvalidAccountData { address, .. })) if address == expected
        ));
    }
}
