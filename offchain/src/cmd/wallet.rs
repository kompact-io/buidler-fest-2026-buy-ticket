// mod channels;
mod generate;
mod show;
mod utxos;

/// Wallet Api
#[derive(clap::Subcommand)]
pub enum Cmd {
    /// Display useful pieces of informations about a known wallet
    Show(show::Args),
    /// Fetch UTxO entries at the wallet's address; requires `Cardano` connection
    Utxos(utxos::Args),
}

impl Cmd {
    pub(crate) fn run(self) {
        match self {
            // Cmd::Channels(cmd) => cmd.execute(crate::connector::new()?).await,
            Cmd::Show(cmd) => cmd.run(),
            Cmd::Utxos(cmd) => cmd.run(),
        }
    }
}
