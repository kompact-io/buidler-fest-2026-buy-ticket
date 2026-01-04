use crate::env;
use cardano_connect::CardanoConnect;
use cardano_tx_builder::{Credential, Hash, SigningKey, VerificationKey};
use tokio::runtime::Runtime;

/// Fetch UTxO entries at the wallet's address; requires `Cardano` connection
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Args {
    /// Wallet's signing key; provide either this or --verification-key
    #[clap(
        long,
        env = env::WALLET_SIGNING_KEY
    )]
    signing_key: Option<SigningKey>,

    /// Wallet's verification key; provide either this or --signing-key
    #[clap(long)]
    verification_key: Option<VerificationKey>,
}

impl Args {
    pub(crate) fn run(self) {
        let connector = crate::connector::new().expect("Connector failed");
        let verification_key = self
            .signing_key
            .as_ref()
            .map(VerificationKey::from)
            .or(self.verification_key)
            .expect(
                "missing both --signing-key and --verification-key; please provide at least one",
            );
        let payment_credential = Credential::from_key(Hash::<28>::new(verification_key));
        let rt = Runtime::new().expect("Failed to create Tokio runtime");
        let utxo = rt
            .block_on(connector.utxos_at(&payment_credential, None))
            .unwrap();
        for (input, output) in utxo {
            println!("{input}: {output}");
        }
    }
}
