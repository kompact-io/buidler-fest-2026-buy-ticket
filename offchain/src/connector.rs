use cardano_connect::CardanoConnect;

use crate::config;

pub(crate) fn new() -> impl CardanoConnect {
    use cardano_connect_blockfrost::Blockfrost;
    let project_id = config::expect_var(config::BLOCKFROST_PROJECT_ID);
    Blockfrost::new(project_id)
}
