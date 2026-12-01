use solana_keypair::{EncodableKey, Keypair};
use solana_pubkey::Pubkey;
use solana_rpc_client::{api::config::CommitmentConfig, nonblocking::rpc_client::RpcClient};
use std::sync::OnceLock;

pub(crate) type ExampleResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn load_dotenv() {
    static DOTENV: OnceLock<()> = OnceLock::new();
    DOTENV.get_or_init(|| {
        let _ = dotenvy::dotenv();
    });
}

pub(crate) fn rpc_url() -> ExampleResult<String> {
    load_dotenv();
    Ok(std::env::var("TEST_RPC_URL")?)
}

pub(crate) fn rpc_client() -> ExampleResult<RpcClient> {
    Ok(RpcClient::new_with_commitment(
        rpc_url()?,
        CommitmentConfig::confirmed(),
    ))
}

pub(crate) fn payer() -> ExampleResult<Keypair> {
    load_dotenv();
    Ok(Keypair::read_from_file(std::env::var("TEST_PAYER_PATH")?)?)
}

pub(crate) fn pubkey_from_env(name: &str) -> ExampleResult<Pubkey> {
    load_dotenv();
    let value = std::env::var(name).map_err(|_| format!("{name} must be set to a public key"))?;
    value
        .parse()
        .map_err(|error| format!("{name} must be a valid public key: {error}").into())
}
