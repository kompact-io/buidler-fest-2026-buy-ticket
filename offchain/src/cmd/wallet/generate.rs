use crate::bytes;

/// Generate a new Ed25519 private key.
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Args {}

impl Args {
    pub(crate) fn run(self) {
        println!("{}", hex::encode(bytes::generate()));
    }
}
