#![cfg(test)]

#[path = "../rpc_connection.rs"]
mod rpc_connection;

mod builder;
mod buy_exact;
mod claim_creator_fee;
mod claim_prize_idempotent;
mod curve;
mod define_winner_and_claim_prize_idempotent;
mod define_winner_idempotent;
mod fund_migration;
mod global_config;
mod launch;
mod launch_with_buy;
mod launch_with_buy_and_fund_migration;
mod launch_with_generated_mint;
mod migrate;
mod new_with_config;
mod pool_creator_state;
mod prize_pool;
mod sell_all;
mod sell_exact;
mod sell_percentage;
mod trading_fixture;
