//! Sell the full balance from a fresh curve and verify the user's Token-2022 ATA closes.

use super::rpc_connection::ExampleResult;
use super::trading_fixture::launch_and_buy;

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn sell_all() -> ExampleResult {
    let fixture = launch_and_buy().await?;
    let before = fixture.token_balance().await?;
    assert!(before > 0);
    fixture
        .client
        .sell_all(&fixture.user, fixture.mint, 1)
        .await?;
    let account = fixture
        .client
        .rpc()
        .get_account_with_commitment(&fixture.ata, fixture.client.rpc().commitment())
        .await?;
    assert!(
        account.value.is_none(),
        "sell_all should close the user's ATA"
    );
    Ok(())
}
