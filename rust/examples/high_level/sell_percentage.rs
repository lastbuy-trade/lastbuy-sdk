//! Sell a percentage of the current balance; the SDK rounds the token input down.

use super::rpc_connection::ExampleResult;
use super::trading_fixture::launch_and_buy;
use lastbuy_sdk::constants::FEE_DENOMINATOR;

const SELL_PERCENTAGE_BPS: u16 = 2_550;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn sell_percentage() -> ExampleResult {
    let fixture = launch_and_buy().await?;
    let before = fixture.token_balance().await?;
    let expected_sold =
        (u128::from(before) * u128::from(SELL_PERCENTAGE_BPS) / u128::from(FEE_DENOMINATOR)) as u64;
    assert!(expected_sold > 0 && expected_sold < before);
    fixture
        .client
        .sell_percentage(&fixture.user, fixture.mint, SELL_PERCENTAGE_BPS, 1)
        .await?;
    let after = fixture.token_balance().await?;
    assert_eq!(
        after,
        before - expected_sold,
        "percentage sale should round down and leave a nonzero balance"
    );
    Ok(())
}
