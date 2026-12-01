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

`LastBuyClient::from_url(url)` defaults to confirmed commitment and waits up to
60 seconds for confirmation. Use `without_confirmation()` to return on RPC
acceptance. Launch requires `WSOL_ID` to sort before the new mint's public key.

For a generated mint, `client.launch_with_generated_mint(user, launch_args,
LaunchMode::Plain).await?` returns the transaction signature. If you need the mint
address before submission, call `generate_mint_keypair()` and pass the returned
keypair to `client.launch(user, &mint_keypair, launch_args).await?`.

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

The [low-level examples](./examples/low_level) use direct instruction builders. The [high-level examples](./examples/high_level) use `LastBuyClient`. Each operation is a separately ignored test that performs a real RPC operation.

### Prerequisites

From `rust/`, configure a `.env` file or export the following values.

```env
TEST_RPC_URL=https://api.devnet.solana.com
TEST_PAYER_PATH=/path/to/your/keypair.json
```

Use a cluster with the LastBuy program, V1 transaction support, and initialized global config. Transaction examples require a funded payer and fee recipients. Read-only `global_config`, `builder`, and `new_with_config` need only `TEST_RPC_URL`, while `curve` and `prize_pool` also need `TEST_MINT`. Launch workflows create their own mints. Examples do not airdrop or rewrite global configuration.

| Input | Required state |
| --- | --- |
| `TEST_BUY_MINT` | Active curve with enough remaining buy headroom for the example's 0.01 SOL input. |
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

All live examples are ignored by default, so ordinary `cargo test` does not contact an RPC. These examples submit real transactions and can mutate on-chain state.

## License
Apache-2.0
