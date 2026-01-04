mod generate;
mod show;
mod tx;

/// A utility for constructing and driving Konduit's stages
#[derive(clap::Parser)]
#[clap(version = env!("CARGO_PKG_VERSION"), about, long_about = None)]
#[clap(propagate_version = true)]
pub(crate) enum Cmd {
    #[clap(subcommand)]
    Gen(generate::Cmd),

    #[clap(subcommand)]
    Show(show::Cmd),

    #[clap(subcommand)]
    Tx(tx::Cmd),
}

impl Cmd {
    pub(crate) fn run(self) {
        match self {
            Self::Gen(cmd) => cmd.run(),
            Self::Show(cmd) => cmd.run(),
            Self::Tx(cmd) => cmd.run(),
        };
    }
}
