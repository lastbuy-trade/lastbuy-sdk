#[cfg(feature = "pda")]
mod pda {
    use lastbuy_sdk::derive_token_registry;
    #[cfg(feature = "token-metadata")]
    use lastbuy_sdk::token_metadata::registry_hash;
    use solana_pubkey::pubkey;

    #[test]
    fn derives_address_and_bump_from_precomputed_hash() {
        // SHA-256 of the length-prefixed UTF-8 fields "ЛУНА 🐕" and "DOG42".
        let hash = [
            29, 173, 181, 179, 17, 183, 33, 96, 200, 73, 232, 186, 144, 129, 153, 206, 58, 196,
            103, 69, 26, 147, 236, 108, 134, 1, 162, 196, 67, 217, 119, 81,
        ];
        let address = pubkey!("JA6Y55jptHZAMhSGe5Kx66QCjku7FiaLQBL3hAaHrkKM");
        assert_eq!(derive_token_registry(&hash), (address, 253));
    }

    #[cfg(feature = "token-metadata")]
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
            let hash = registry_hash(name, symbol).unwrap();
            assert_eq!(hash, registry_hash("ЛУНА 🐕", uppercase).unwrap());
            assert_eq!(derive_token_registry(&hash).0, expected);
        }
    }
}

#[cfg(feature = "instructions")]
mod launch {
    use lastbuy_sdk::{
        ANCHOR_DISCRIMINATOR_SIZE, AccountCounts, LaunchInstruction, LaunchInstructionArgs,
        LaunchInstructionCtx, MAX_TOKEN_URI_LEN, PROGRAM_ID, SYSTEM_PROGRAM_ID, SdkError,
        SdkResult, TokenMetadataError, derive_event_authority, launch_size,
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
            Err(SdkError::TokenMetadata(TokenMetadataError::MetadataTooLong))
        ));
        assert!(matches!(
            build("A\u{200b}", "DOG", &uri),
            Err(SdkError::TokenMetadata(
                TokenMetadataError::InvalidTokenName
            ))
        ));
        assert!(matches!(
            build("Dog", "DОG", &uri),
            Err(SdkError::TokenMetadata(
                TokenMetadataError::InvalidTokenSymbol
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
        derive_token_registry, token_metadata::registry_hash,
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
        let hash = registry_hash("Dog", "DOG").unwrap();
        let expected = derive_token_registry(&hash).0;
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
