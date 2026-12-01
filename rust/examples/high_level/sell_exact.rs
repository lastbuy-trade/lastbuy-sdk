//! Sell a chosen token amount from a freshly launched and purchased curve.

use super::rpc_connection::ExampleResult;
use super::trading_fixture::launch_and_buy;
use lastbuy_sdk::instructions::SellExactInstructionArgs;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn sell_exact() -> ExampleResult {
    let fixture = launch_and_buy().await?;
    let before = fixture.token_balance().await?;
    let tokens_in = before / 2;
    assert!(tokens_in > 0);
    fixture
        .client
        .sell_exact(
            &fixture.user,
            fixture.mint,
            SellExactInstructionArgs {
                tokens_in,
                min_sol_out: 1,
            },
        )
        .await?;
    let after = fixture.token_balance().await?;
    assert_eq!(after, before - tokens_in);
    Ok(())
}
