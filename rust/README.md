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
lastbuy-sdk = "0.4.0"
```

Set `default-features = false` to select individual features. Enable `client`
for the high-level API.

## Feature flags

| Feature | What it enables |
| --- | --- |
| `full` (default) | `events`, `parse-events`, `accounts`, `instructions`, `pda`, `error`, `math` |
| `client` | `LastBuyClient` for async RPC reads and V1 transactions. Enables `accounts` and `instructions`. |
| `instructions` | Instruction builders. Enables `pda`, `types`, and `error`. |
| `accounts` | Borsh account types. Enables `types`. |
| `events` | Anchor event types |
| `parse-events` | Event instruction parsing. Enables `events` and `error`. |
| `types` | Shared configuration and curve status types |
| `pda` | Program address derivation |
| `error` | `SdkError` / `SdkResult` |
| `math` | Integer quotes, swap fees, price, market cap, and buy limits. Enables `error`. |
| `dev` | Admin instruction builders. Enables `instructions`. |

## Usage

### High-level client

Add the SDK with the `client` feature enabled.

```toml
[dependencies]
lastbuy-sdk = { version = "0.4.0", default-features = false, features = ["client"] }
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
