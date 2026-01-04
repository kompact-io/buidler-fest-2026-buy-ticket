use cardano_tx_builder::{
    Address, Credential, Hash, NetworkId, SigningKey, VerificationKey, address::kind::Shelley,
};

use crate::env;

/// Display useful pieces of informations about a key/credential
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Args {
    #[clap(long)]
    signing_key: Option<SigningKey>,

    #[clap(long)]
    verification_key: Option<VerificationKey>,

    #[clap(long)]
    vkh: Option<Hash<28>>,

    /// Address default to mainnet. Set to output testnet.
    #[clap(
        long,
        default_value_t = if std::env::var(env::NETWORK).unwrap_or_default() == "mainnet" { NetworkId::MAINNET } else { NetworkId::TESTNET },
    )]
    network_id: NetworkId,
}

impl Args {
    pub(crate) fn run(self) {
        let cred = Cred::new(
            Some(self.network_id),
            self.signing_key,
            self.verification_key,
            self.vkh,
        );
        if cred.is_some() {
            cred.show(None);
        } else {
            println!("No details available")
        }
    }
}

pub struct Cred {
    pub verification_key: Option<VerificationKey>,
    pub vkh: Option<Hash<28>>,
    pub address: Option<Address<Shelley>>,
}

impl Cred {
    pub fn new(
        network_id: Option<NetworkId>,
        signing_key: Option<SigningKey>,
        verification_key: Option<VerificationKey>,
        vkh: Option<Hash<28>>,
    ) -> Self {
        let verification_key = signing_key
            .as_ref()
            .map(VerificationKey::from)
            .or(verification_key);
        let vkh = verification_key.as_ref().map(Hash::<28>::new).or(vkh);
        let address = vkh.and_then(|vkh| {
            network_id.map(|network_id| Address::new(network_id, Credential::from_key(vkh)))
        });
        Self {
            verification_key,
            vkh,
            address,
        }
    }

    pub fn show(&self, label: Option<String>) {
        if !self.is_some() {
            return;
        }
        let prefix = label.map(|x| format!("{x}_")).unwrap_or("".to_string());
        if let Some(verification_key) = self.verification_key {
            println!(
                "{}verification_key={}",
                prefix,
                verification_key.to_string()
            );
        }
        if let Some(vkh) = self.vkh {
            println!("{}vkh={}", prefix, vkh.to_string());
        }
        if let Some(address) = &self.address {
            println!("{}address={}", prefix, address.to_string());
        }
    }

    pub fn is_some(&self) -> bool {
        self.vkh.is_some()
    }
}
