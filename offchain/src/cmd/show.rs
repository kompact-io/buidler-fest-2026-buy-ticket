mod config;
mod tip;

/// Data manipulation
#[derive(clap::Subcommand)]
pub enum Cmd {
    Config(config::Cmd),
    Tip(tip::Cmd),
}

impl Cmd {
    pub(crate) fn run(self) {
        match self {
            Cmd::Config(cmd) => cmd.run(),
            Cmd::Tip(cmd) => cmd.run(),
        };
    }
}
