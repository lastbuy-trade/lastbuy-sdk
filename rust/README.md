# lastbuy-sdk

Rust SDK for the LastBuy bonding curve program on Solana.

- Use the **low-level API** to build instructions, derive PDAs, decode accounts
  and events, or quote trades.
- Enable **`client`** to use `LastBuyClient` for async account reads and V1
  transactions. It resolves the accounts needed for launches, trades, prize
  claims, and migration. You supply the signers.

The SDK uses program ID `Lbuyii1PVUvt9xToGuyUf6CQCDbdRRzzo8SsHuNYMkf` on
mainnet-beta, devnet, and testnet.

## Installation

The default features include the low-level API and quote helpers.

```toml
[dependencies]
lastbuy-sdk = "0.6.0"
```

Set `default-features = false` to select individual features. Enable `client`
for the high-level API.

## Feature flags

| Feature | What it enables |
| --- | --- |
| `full` (default) | `events`, `parse-events`, `accounts`, `instructions`, `pda`, `token-metadata`, `error`, `math` |
| `client` | `LastBuyClient` for async RPC reads and V1 transactions. Enables `accounts` and `instructions`. |
| `instructions` | Instruction builders. Enables `pda`, `token-metadata`, `types`, and `error`. |
| `accounts` | Borsh account types and registry cooldown checks. Enables `types`. |
| `events` | Anchor event types |
| `parse-events` | Event instruction parsing. Enables `events` and `error`. |
| `types` | Shared configuration and curve status types |
| `pda` | Program address derivation, including registry PDAs from precomputed hashes. |
| `token-metadata` | Token name, symbol and URI validation, name and symbol normalization, and registry hashing. Enables `error`. |
| `error` | `SdkError` / `SdkResult` |
| `math` | Integer quotes, swap fees, price, market cap, and buy limits. Enables `error`. |
| `dev` | Admin instruction builders. Enables `instructions`. |

## Usage

### High-level client

Add the SDK with the `client` feature enabled.

```toml
[dependencies]
lastbuy-sdk = { version = "0.6.0", default-features = false, features = ["client"] }
solana-keypair = "3.0.1"
solana-pubkey = "4.4.0"
```

```rust,no_run
use lastbuy_sdk::{
    LastBuyClient, SdkResult, generate_mint_keypair,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
};
use solana_keypair::{Keypair, Signer};
use solana_pubkey::Pubkey;

async fn launch(rpc_url: &str, payer: &Keypair) -> SdkResult<Pubkey> {
    let client = LastBuyClient::from_url(rpc_url);
    let mint = generate_mint_keypair();
    client
        .launch(
            payer,
            &mint,
            LaunchInstructionArgs {
                token_name: "Demo Token".into(),
                token_symbol: "DEMO".into(),
                token_uri: "https://example.com/token.json".into(),
            },
        )
        .await?;
    Ok(mint.pubkey())
}

async fn buy(
    rpc_url: &str,
    payer: &Keypair,
    mint: Pubkey,
    sol_in: u64,
    min_tokens_out: u64,
) -> SdkResult<()> {
    let client = LastBuyClient::from_url(rpc_url);
    let signature = client
        .buy_exact(
            payer,
            mint,
            BuyExactInstructionArgs {
                sol_in,
                min_tokens_out,
            },
        )
        .await?;

    println!("Confirmed transaction: {signature}");
    Ok(())
}
```

`from_url` uses confirmed commitment and waits up to 60 seconds for transaction
confirmation. Use `LastBuyClient::new` to supply an existing nonblocking
`RpcClient`. The builder can override confirmation settings or return after RPC
acceptance with `without_confirmation()`. [Builder example](./examples/high_level/builder.rs)
[Injected RPC example](./examples/high_level/new_with_config.rs)

For launches, use `generate_mint_keypair()` and `launch` when you need the mint
address before submission. `launch_with_generated_mint` generates the keypair
internally and returns the transaction signature. [Explicit mint example](./examples/high_level/launch.rs)
[Generated mint example](./examples/high_level/launch_with_generated_mint.rs)

### Token registry

Starting with 0.6.0, `LaunchInstruction::new` and all client launch methods
derive the writable registry PDA automatically. The launch still takes the same
arguments and signers.

The program reserves each normalized name and symbol pair for 24 hours after
every successful launch, across all creators. A different URI or mint does
not change the registry key. The original display strings are preserved.

| Field | UTF-8 byte limit before normalization | Registry rules |
| --- | --- | --- |
| Name | 64 | Reject blank names, controls and invisible characters. Trim and collapse whitespace, then uppercase. |
| Symbol | 20 | Require at least one character. Allow ASCII digits and letters from a single script (Latin, Cyrillic or Han), then uppercase. |
| URI | 200 | Excluded from the key. |

Enable just `token-metadata` to validate input and normalize the name and symbol
without building an instruction or deriving a PDA. Invalid metadata returns
`SdkError::TokenMetadata(TokenMetadataError)`.

```rust
use lastbuy_sdk::token_metadata;

fn main() -> lastbuy_sdk::SdkResult<()> {
    token_metadata::validate("  Demo  Token ", "dEmO", "https://example.com/token.json")?;
    let (name, symbol) = token_metadata::normalize_name_and_symbol("  Demo  Token ", "dEmO")?;
    assert_eq!(name, "DEMO TOKEN");
    assert_eq!(symbol, "DEMO");
    Ok(())
}
```

Use `token_metadata::registry_hash` with the original name and symbol to get
the 32-byte registry seed. If you already have this hash, only the `pda`
feature is required to derive the address and bump.

```rust
use lastbuy_sdk::{derive_token_registry, token_metadata};

fn main() -> lastbuy_sdk::SdkResult<()> {
    let hash = token_metadata::registry_hash("Demo Token", "DEMO")?;
    let (address, bump) = derive_token_registry(&hash);
    println!("{address} (bump {bump})");
    Ok(())
}
```

`client.token_registry(name, symbol).await?` returns `None` for an unregistered
pair. An existing `TokenRegistryEntry` retains `origin_mint` and `created_at`
from the first launch and updates `last_created_at` on each successful relaunch.

```rust,no_run
use lastbuy_sdk::{LastBuyClient, SdkResult};

async fn can_launch(client: &LastBuyClient, now_unix_secs: i64) -> SdkResult<bool> {
    let entry = client.token_registry("Demo Token", "DEMO").await?;
    Ok(entry.is_none_or(|entry| entry.can_launch_at(now_unix_secs)))
}
```

The registry lookup is optional.
The program enforces the cooldown using its own clock and the current registry
entry when the transaction executes.

### Low-level instructions

Derive account addresses with `derive_curve(&mint)` and
`derive_global_config()`. The instruction builder below uses the decoded
`CurveState` and `GlobalConfig`. Add `solana-instruction` and `solana-pubkey` as
direct dependencies when using their types.

```rust
use lastbuy_sdk::{
    SdkResult,
    accounts::{CurveState, GlobalConfig},
    instructions::{BuyExactInstruction, BuyExactInstructionArgs, BuyExactInstructionCtx},
};
use solana_instruction::Instruction;
use solana_pubkey::Pubkey;

fn build_buy(
    user: Pubkey,
    curve: &CurveState,
    global: &GlobalConfig,
    args: BuyExactInstructionArgs,
) -> SdkResult<Instruction> {
    BuyExactInstruction::new(
        BuyExactInstructionCtx {
            user,
            creator: curve.creator,
            mint: curve.mint,
            fee_recipient_1: global.fees.fee_recipient_1,
            fee_recipient_2: global.fees.fee_recipient_2,
        },
        args,
    )
}
```

The runnable example shows how to create the buyer's Token-2022 associated
token account and submit the instruction in a V1 transaction. [Low-level buy example](./examples/low_level/buy_exact.rs)

### Quote trades with integer math

Enable `math` if you disable default features. Quotes use lamports, token atoms,
and fee rates in basis points. For an existing curve, use its current virtual
reserves and the rates from `GlobalConfig.fees`. Subtract fees from the SOL input
before quoting a buy and from `gross_sol_out` after quoting a sell.

```rust
use lastbuy_sdk::{
    constants::program::{INITIAL_VIRTUAL_SOL_RESERVES, INITIAL_VIRTUAL_TOKEN_RESERVES},
    error::{MathError, SdkResult},
    math::{calculate_buy_amount_out, calculate_swap_fee_split},
};

fn main() -> SdkResult<()> {
    let gross_lamports = 1_000_000_000;
    // Protocol, creator, and last-buyer fees in basis points. Winner undefined.
    let fees = calculate_swap_fee_split(gross_lamports, 100, 30, 70, false)?;
    let net_lamports = gross_lamports
        .checked_sub(fees.total_fee)
        .ok_or(MathError::Overflow)?;
    let quote = calculate_buy_amount_out(
        INITIAL_VIRTUAL_SOL_RESERVES,
        INITIAL_VIRTUAL_TOKEN_RESERVES,
        net_lamports,
    )?;
    assert_eq!(quote.tokens_out, 50_863_775_023_833);
    Ok(())
}
```

Use `max_buy_lamports` to find the largest gross buy that fits before migration.
[Math examples and edge cases](./tests/math.rs)

## Examples

The [low-level examples](./examples/low_level) use direct instruction builders. The [high-level examples](./examples/high_level) use `LastBuyClient`. Each operation is a separately ignored test that performs a real RPC operation.

### Prerequisites

From `rust/`, configure a `.env` file or export the following values.

```env
TEST_RPC_URL=https://api.devnet.solana.com
TEST_PAYER_PATH=/path/to/your/keypair.json
```

Use a cluster with the LastBuy program, V1 transaction support, and initialized global config. Transaction examples require a funded payer and fee recipients. Read-only `global_config`, `builder`, and `new_with_config` need only `TEST_RPC_URL`, while `curve` and `prize_pool` also need `TEST_MINT`. Launch workflows create their own mints. Examples do not airdrop or rewrite global configuration.

`TEST_BUY_MINT`, `TEST_SELL_MINT`, and `TEST_FUND_MIGRATION_MINT` are used by low-level examples. Their high-level counterparts launch fresh mints.

| Input | Required state |
| --- | --- |
| `TEST_BUY_MINT` | Active curve with enough remaining buy headroom for `MIN_SOL_IN_THRESHOLD` lamports. |
| `TEST_SELL_MINT` | Active curve with tokens in the payer's Token-2022 ATA. |
| `TEST_FUND_MIGRATION_MINT` | Active curve eligible for migration funding. |
| `TEST_GRADUATED_MINT` | Funded, graduated, unmigrated curve. Global config must point to working Raydium programs. |
| `TEST_MIGRATED_MINT` | Migrated pool. For creator-fee claim, payer matches its recorded migration funder. |
| `TEST_WINNER_MINT` | Active curve with elapsed winner timer and payer as last buyer/canonical winner. |
| `TEST_PRIZE_MINT` | Defined winner is payer and prize is unclaimed. |
| `TEST_DEFINE_AND_CLAIM_MINT` | Active curve with elapsed timer, payer as last buyer, and a claimable prize. |
| `TEST_MINT` | Existing mint for read-only curve/prize-pool account reads. |

Winner, prize, migration, and claim operations mutate state. Use dedicated fixtures and reset or replace them before rerunning a full low-level or high-level suite.

### Run examples

Run only one operation by filtering on its module name.

```bash
cargo test --example low_level -- --ignored --exact buy_exact::buy_exact
cargo test --features client --example high_level -- --ignored --exact buy_exact::buy_exact
```

All live examples are ignored by default, so ordinary `cargo test` does not contact an RPC. The transaction examples can mutate on-chain state.

## License
Apache-2.0
