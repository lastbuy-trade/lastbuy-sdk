# lastbuy-sdk

Low-level Rust SDK for the LastBuy bonding curve program on Solana.

This crate provides instruction builders, PDA derivation helpers, account/event types, discriminators, constants, error types, and integer math for trading on the LastBuy bonding curve.

The optional `client` feature adds async RPC account readers and V1 transaction
workflows. It uses an injected nonblocking `RpcClient`; callers provide signers
for each operation.

## Program
- Program ID: `Lbuyii1PVUvt9xToGuyUf6CQCDbdRRzzo8SsHuNYMkf` (same on mainnet-beta, devnet, and testnet)

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
lastbuy-sdk = "0.3.1"
```

By default the crate enables the `full` feature set. You can trim dependencies via feature flags:

```toml
[dependencies]
lastbuy-sdk = { version = "0.3.1", default-features = false, features = ["instructions", "pda", "types"] }
```

## Feature flags

| Feature | What it enables |
| --- | --- |
| `full` (default) | `events`, `parse-events`, `accounts`, `instructions`, `pda`, `error`, `math` |
| `instructions` | Instruction builders (`buy_exact`, `sell_exact`, `launch`, etc.), requires `pda`, `types`, `error` |
| `accounts` | Borsh types for decoding account data (`CurveState`, `GlobalConfig`, `PrizePool`, `PoolCreatorState`) |
| `events` | Anchor event types and discriminators |
| `parse-events` | Event instruction parsing, requires `events`, `error` |
| `types` | Shared types (`FeeConfig`, `ProtocolConfig`, `AdminConfig`, `RaydiumConfig`, `CurveStatus`) |
| `pda` | PDA derivation helpers for all program PDAs |
| `error` | `SdkError` / `SdkResult` |
| `math` | Integer trade quotes, swap fees, curve metrics, and `MathError`. Enables `error`. |
| `dev` | Admin-only instructions (enabled additionally when needed) |
| `client` | Async RPC readers and V1 transaction workflows. Enables `accounts` and `instructions`; excluded from `full` and the default feature set. |

## Usage

### Derive PDAs
```rust
use lastbuy_sdk::{derive_curve, derive_global_config};
use solana_pubkey::Pubkey;

let mint = Pubkey::new_unique();
let (curve, _bump) = derive_curve(&mint);
let (global_config, _bump) = derive_global_config();
```

### Build a `buy_exact` instruction
```rust
use lastbuy_sdk::{
    BuyExactInstruction, BuyExactInstructionCtx, BuyExactInstructionArgs,
};
use solana_pubkey::Pubkey;

let ctx = BuyExactInstructionCtx {
    user: user_pubkey,
    // curve creator can be fetched from `curve` PDA
    creator: curve_creator_pubkey,
    mint: mint_pubkey,
    // fee recipients can be fetched from `global_config` PDA
    fee_recipient_1: fee1_pubkey,
    fee_recipient_2: fee2_pubkey,
};
let args = BuyExactInstructionArgs {
    sol_in: 1_000_000_000,      // 1 SOL
    min_tokens_out: 1,          // slippage protection
};
let ix = BuyExactInstruction::new(ctx, args)?;
```

### Submit transactions with the client feature

```toml
[dependencies]
lastbuy-sdk = { path = "../lastbuy-sdk/rust", default-features = false, features = ["client"] }
solana-keypair = "3.0.1"
solana-pubkey = "4.4.0"
solana-rpc-client = "4.3.0"
```

```rust,no_run
use lastbuy_sdk::{
    client::{ConfirmationConfig, LastBuyClient, LastBuyClientConfig, TransactionProcessorConfig},
    instructions::BuyExactInstructionArgs,
};
use solana_keypair::Keypair;
use solana_pubkey::Pubkey;
use solana_rpc_client::{
    api::config::CommitmentConfig,
    nonblocking::rpc_client::RpcClient,
};
use std::time::Duration;

async fn trade(url: String, payer: &Keypair, mint: Pubkey) -> Result<(), Box<dyn std::error::Error>> {
    let client = LastBuyClient::builder(url)
        .commitment(CommitmentConfig::confirmed())
        .request_timeout(Duration::from_secs(30))
        .max_retries(Some(5))
        .confirmation(
            ConfirmationConfig::new(Duration::from_secs(60), Duration::from_millis(500))?
                .with_commitment(CommitmentConfig::finalized()),
        )
        .build();
    client.buy_exact(payer, mint, BuyExactInstructionArgs {
        sol_in: 1_000_000_000,
        min_tokens_out: 1,
    }).await?;
    Ok(())
}

async fn send_without_waiting(rpc: RpcClient, payer: &Keypair, mint: Pubkey) -> Result<(), Box<dyn std::error::Error>> {
    let config = LastBuyClientConfig::default().with_transaction_processor(
        TransactionProcessorConfig::default().without_confirmation(),
    );
    let client = LastBuyClient::new_with_config(rpc, config);
    let signature = client
        .buy_exact(payer, mint, BuyExactInstructionArgs { sol_in: 1_000_000_000, min_tokens_out: 1 })
        .await?;
    println!("RPC accepted transaction: {signature}");
    Ok(())
}
```

`LastBuyClient::from_url(url)` is the compact URL-only constructor; it defaults
to confirmed commitment. The builder also accepts a request timeout, commitment,
node retry count, V1 `TransactionConfig`, upstream `RpcSendTransactionConfig`,
and confirmation policy. The request timeout bounds individual HTTP RPC calls;
`ConfirmationConfig`'s timeout bounds the complete post-submit confirmation
phase. `LastBuyClient::new(rpc)` and `new_with_config(rpc, ..)`
preserve the injected client's URL and commitment; configure those on the
`RpcClient` itself. Confirmation defaults to the RPC client's commitment and
waits up to 60 seconds. `ConfirmationConfig::with_commitment` changes the level
the client waits for after submission. Calling `without_confirmation()` returns
as soon as the RPC accepts the signed transaction. The returned signature is
also included in post-submission errors so callers can check its status.

RPC node retries rebroadcast the same signed transaction. `None` delegates to
the node's policy, and `Some(0)` disables node rebroadcasts. The client never
re-signs or automatically retries an operation. Blockhash lookup and preflight
use the RPC client's commitment by default. Setting `preflight_commitment` on
the RPC send config changes the level for both.
The dependency path assumes your checkout is a sibling directory named
`lastbuy-sdk`. Launch requires `WSOL_ID` to sort before
the new mint's public key; the client reports the program error if that
instruction constraint is not met. Available operations include `launch`,
`launch_with_buy`, `launch_with_buy_and_fund_migration`, `buy_exact`,
`sell_exact`, `fund_migration`, `define_winner_idempotent`,
`claim_prize_idempotent`, `claim_creator_fee`, and `migrate`. The composite
launch methods send one atomic V1 transaction and use the creator as the initial
buyer. `migrate` creates the migration pool creator's WSOL and Token-2022 ATAs,
then runs `prepare_migration` immediately before `migrate` in the same V1
transaction. The caller must pass the migration funder as signer to
`claim_creator_fee`. The client preserves the supplied slippage bounds and
returns the transaction signature after the configured confirmation policy.

### Access account discriminators/layout constants
```rust
use lastbuy_sdk::constants::{CURVE_STATE_DISCRIMINATOR, BUY_EXACT_SIZE};
```

### Quote trades with integer math

```toml
[dependencies]
lastbuy-sdk = { version = "0.3.1", default-features = false, features = ["math"] }
```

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

- SOL amounts are in lamports, token amounts are in atoms, and fee rates are in
  basis points. Pass net SOL after fees to `calculate_buy_amount_out`. For a
  sell, subtract swap fees from the `gross_sol_out` returned by
  `calculate_sell_amount_out`. For an existing curve, use its current virtual
  reserves and the swap rates in the `fees` field of `GlobalConfig`.
- `calculate_swap_fee_split` rounds each fee down separately. Set
  `is_winner_defined` once the canonical winner is defined to split the last-buyer
  fee between the protocol and creator. The creator receives any odd lamport.
- `market_cap_lamports` scales by total supply in atoms. `price_lamports` gives
  the price of one whole token and can round down to zero.
- `max_buy_lamports` returns the largest gross input whose net amount fits the
  remaining migration headroom. Pass the live curve's `real_reserves_sol` and
  `migration_threshold_sol_snapshot`. At launch, use zero real reserves and the
  `protocol.migration_threshold_sol` field of `GlobalConfig`. The instruction
  checks trade status, reserve availability, and slippage. `MIN_SOL_IN_THRESHOLD`
  is the minimum gross buy that can update the last buyer and timer.
- Rust indexers can use these helpers directly. Frontend ports can use `BigInt`
  and check overflow at the same product and output widths. The
  [math tests](./tests/math.rs) pin launch, dust, fee, and maximum-buy cases.

The `constants::program` module includes the initial reserves, token supply and
decimals, `constraints`, and `math::FEE_DENOMINATOR`. These constants are
available with any feature set.

## Examples

The [`examples/`](./examples) directory contains minimal, runnable examples that send transactions to a Solana RPC. Each example shows only the logic for that instruction and its direct dependencies.

### Prerequisites

Create a `.env` file in `rust/` with:

```env
TEST_RPC_URL=https://api.devnet.solana.com
TEST_PAYER_PATH=/path/to/your/keypair.json
```

Assumptions:
- The global config is already initialized.
- The payer and fee recipients are already funded (no airdrops).
- Replace placeholder pubkeys in each example with values relevant to your setup.

### Running examples

```bash
cd rust
cargo run --example launch
cargo run --example buy_exact
cargo run --example sell_exact
cargo run --example fund_migration
cargo run --example define_winner_idempotent
cargo run --example claim_prize_idempotent
cargo run --example claim_creator_fee
cargo run --example migrate  # runs prepare_migration + migrate together
```

> **Note:** These examples hit a real RPC and mutate on-chain state. Use devnet and a dedicated test keypair. Admin/dev-gated instructions are not included.

## License
Apache-2.0
