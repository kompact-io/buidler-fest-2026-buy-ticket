use cardano_tx_builder::{Address, Credential, Hash, VerificationKey};

use crate::config::Config;

/// Display useful pieces of information about the config
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Cmd {}

impl Cmd {
    pub(crate) fn run(self) {
        let config = Config::get();
        let wallet_address = Address::new(
            config.network_id,
            Credential::from_key(Hash::<28>::new(VerificationKey::from(&config.wallet))),
        );
        println!("NETWORK {:#}", config.network_id);
        println!("SCRIPT HOST {:#}", config.script_host);
        println!("ISSUER HASH {:#}", config.issuer_hash);
        println!("WALLET ADDRESS : {:#}", wallet_address);
    }
}
