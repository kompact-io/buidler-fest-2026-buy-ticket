use cardano_connect::CardanoConnect;
use tokio::runtime::Runtime;

use crate::{app::txs::AppState, config::Config, connector};

/// Create and submit txs
#[derive(clap::Subcommand)]
pub enum Cmd {
    // Mint the next ticket
    Mint,
}

impl Cmd {
    pub(crate) fn run(self) {
        match self {
            Cmd::Mint => {
                // Connector
                let connector = connector::new();
                // Config
                let config = Config::get();
                let rt = Runtime::new().expect("Failed to create Tokio runtime");
                let res = rt
                    .block_on(async {
                        let app_state = AppState::new(config, &connector).await.unwrap();
                        let mint_tx = app_state.mint().unwrap();
                        connector.submit(&mint_tx).await
                    })
                    .unwrap();
                println!("END {:?}", res);
            }
        }
    }
}
