use crate::{
    app::{txs::AppState, validators::issuer},
    config::Config,
    connector,
    script_params::extract_params,
};
use cardano_connect::CardanoConnect;
use cardano_tx_builder::{Credential, Datum, Hash, VerificationKey, constr};
use tokio::runtime::Runtime;

/// Display useful pieces of information from tip
#[derive(Debug, clap::Args)]
#[clap(disable_version_flag(true))]
pub(crate) struct Cmd {}

impl Cmd {
    pub(crate) fn run(self) {
        let connector = connector::new();
        let config = Config::get();
        let rt = Runtime::new().expect("Failed to create Tokio runtime");
        let app_state = rt.block_on(AppState::new(config, &connector)).unwrap();
        // FIXME :: Implement pretty display and use that instead
        println!("{:#?}", app_state);
    }
}
