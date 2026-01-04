use crate::config::Config;

/// Display useful pieces of informations about the config
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Cmd {}

impl Cmd {
    pub(crate) fn run(self) {
        println!("{:#?}", Config::get());
    }
}
