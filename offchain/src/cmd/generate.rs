use crate::{bytes, config};

/// Generates outputs to put in an `.env` file
#[derive(clap::Subcommand)]
pub enum Cmd {
    /// Generate wallet signing key
    Wallet,
}

impl Cmd {
    pub(crate) fn run(self) {
        match self {
            Cmd::Wallet => {
                println!("{}=\"{}\"", config::WALLET, hex::encode(bytes::generate()));
            }
        }
    }
}
