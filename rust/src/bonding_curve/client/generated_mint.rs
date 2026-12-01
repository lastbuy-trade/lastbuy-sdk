use solana_keypair::Keypair;
use solana_signer::Signer;

use crate::constants::WSOL_ID;

/// Generate a keypair whose public key sorts after the WSOL mint.
pub fn generate_mint_keypair() -> Keypair {
    loop {
        let candidate = Keypair::new();
        if WSOL_ID < candidate.pubkey() {
            return candidate;
        }
    }
}
