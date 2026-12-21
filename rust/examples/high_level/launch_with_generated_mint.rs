//! Launch locally generated qualifying mints in plain, buy, and buy-plus-funding modes.

use std::time::{SystemTime, UNIX_EPOCH};

use super::rpc_connection::{ExampleResult, payer, rpc_client};
use lastbuy_sdk::{
    LastBuyClient,
    client::LaunchMode,
    constants::MIN_SOL_IN_THRESHOLD,
    instructions::{BuyExactInstructionArgs, LaunchInstructionArgs},
};

#[tokio::test]
#[ignore = "requires a configured Solana RPC"]
async fn launch_with_generated_mint() -> ExampleResult {
    let rpc = rpc_client()?;
    let user = payer()?;
    let client = LastBuyClient::new(rpc);
    let run_id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let modes = [
        LaunchMode::Plain,
        LaunchMode::WithBuy(BuyExactInstructionArgs {
            sol_in: MIN_SOL_IN_THRESHOLD,
            min_tokens_out: 1,
        }),
        LaunchMode::WithBuyAndFundMigration(BuyExactInstructionArgs {
            sol_in: MIN_SOL_IN_THRESHOLD,
            min_tokens_out: 1,
        }),
    ];
    for (index, mode) in modes.into_iter().enumerate() {
        let signature = client
            .launch_with_generated_mint(
                &user,
                LaunchInstructionArgs {
                    token_name: format!("Generated Launch {run_id} {index}"),
                    token_symbol: format!("GL{index}"),
                    token_uri: format!("https://example.invalid/generated-{index}.json"),
                },
                mode,
            )
            .await?;
        let status = client.rpc().get_signature_status(&signature).await?;
        assert!(
            status.as_ref().is_some_and(|status| status.is_ok()),
            "generated launch {index} did not confirm: {status:?}"
        );
    }
    Ok(())
}
