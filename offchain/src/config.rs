//! App config including environment variable names used throughout the command-line.
//! Certain flags/options are expect to be passed directly as environment variables

use cardano_tx_builder::{
    Address, Hash, NetworkId, SigningKey,
    address::kind::{self, Shelley},
};

/// Blockfrost project id
pub const BLOCKFROST_PROJECT_ID: &str = "BLOCKFROST_PROJECT_ID";

/// Network
/// Could be infered but easier to just read it explicitly
pub const NETWORK: &str = "NETWORK";

/// Wallet signing key.
/// This is the main wallet to manage funds between users.
pub const WALLET: &str = "WALLET";

/// App config
pub const SCRIPT_HOST: &str = "SCRIPT_HOST";
pub const ISSUER_HASH: &str = "ISSUER_HASH";

#[derive(Debug, Clone)]
pub struct Config {
    pub network_id: NetworkId,
    pub wallet: SigningKey,
    pub script_host: Address<Shelley>,
    pub issuer_hash: Hash<28>,
}

impl Config {
    pub fn get() -> Self {
        Config {
            network_id: get_network(NETWORK),
            wallet: get_signing_key(WALLET),
            script_host: get_address(SCRIPT_HOST),
            issuer_hash: get_hash(ISSUER_HASH),
        }
    }
}

pub fn expect_var(var: &str) -> String {
    std::env::var(var).expect("Expect `{var}`")
}

pub fn get_network(var: &str) -> NetworkId {
    if expect_var(var) == "mainnet" {
        NetworkId::MAINNET
    } else {
        NetworkId::TESTNET
    }
}

fn get_signing_key(var: &str) -> SigningKey {
    SigningKey::from(
        <[u8; 32]>::try_from(hex::decode(expect_var(var)).expect("Invalid hex"))
            .expect("Hex wrong length"),
    )
}

fn get_address(var: &str) -> Address<kind::Shelley> {
    <Address<kind::Shelley>>::try_from(expect_var(var).as_str()).expect("Cannot parse SCRIPT_HOST")
}

fn get_hash(var: &str) -> Hash<28> {
    Hash::<28>::from(
        <[u8; 28]>::try_from(hex::decode(expect_var(var)).expect("Invalid hex"))
            .expect("Hex wrong length"),
    )
}
