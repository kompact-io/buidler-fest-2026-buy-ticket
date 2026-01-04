use core::fmt;
use std::{
    collections::BTreeMap,
    iter,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use cardano_connect::CardanoConnect;
use cardano_tx_builder::{
    Address, ChangeStrategy, Credential, Hash, Input, NetworkId, Output, ProtocolParameters,
    SlotBound, Transaction, Value, VerificationKey,
    address::kind::{self},
    transaction::state::ReadyForSigning,
};

use crate::{
    app::validators::issuer::{self, IssuerParams, IssuerState},
    config::Config,
    script_params::extract_params,
};

#[derive(Debug, Clone)]
pub struct AppState {
    network_id: NetworkId,
    protocol_parameters: ProtocolParameters,
    config: Config,
    wallet: BTreeMap<Input, Output>,
    issuer: IssuerState,
}

impl AppState {
    pub async fn new(config: Config, connector: &impl CardanoConnect) -> anyhow::Result<Self> {
        // NETWORK
        let protocol_parameters = connector.protocol_parameters().await?;
        let network_id = if connector.network().is_mainnet() {
            NetworkId::MAINNET
        } else {
            NetworkId::TESTNET
        };

        // WALLET
        let wallet = connector
            .utxos_at(
                &Credential::from_key(Hash::<28>::new(&VerificationKey::from(&config.wallet))),
                None,
            )
            .await?;

        // APP
        let reference_input = connector
            .utxos_at(
                &config.script_host.payment(),
                config.script_host.delegation().as_ref(),
            )
            .await?
            .into_iter()
            .find(|(_i, o)| {
                o.script()
                    .is_some_and(|s| Hash::<28>::from(s) == config.issuer_hash)
            })
            .ok_or(anyhow::anyhow!("No reference input found"))?;
        let script = reference_input
            .1
            .script()
            .ok_or(anyhow::anyhow!("Expected script"))?
            .script();
        let issuer_params = IssuerParams::from_extract(extract_params(script))?;
        let issuer_utxo = connector
            .utxos_at(&Credential::from_script(config.issuer_hash), None)
            .await?
            .into_iter()
            .find(|(_i, o)| o.value().assets().contains_key(&issuer_params.beacon.0))
            .ok_or(anyhow::anyhow!("No issuer found"))?;
        let issuer = IssuerState::new(reference_input, issuer_params, issuer_utxo)?;
        Ok(Self {
            network_id,
            protocol_parameters,
            config,
            wallet,
            issuer,
        })
    }

    pub fn utxos(&self) -> BTreeMap<Input, Output> {
        self.wallet
            .clone()
            .into_iter()
            .chain(iter::once(self.issuer.utxo.clone()))
            .chain(iter::once(self.issuer.reference.clone()))
            .collect()
    }

    pub fn treasury_output(&self, upper_bound: &Duration) -> Output {
        let (payment, delegation) = &self.issuer.params.treasury;
        let mut address = Address::<kind::Shelley>::new(self.network_id, payment.clone());
        if let Some(delegation) = delegation {
            address = address.with_delegation(delegation.clone());
        }

        let amount = if (upper_bound.as_millis() as u64) < self.issuer.params.switch_slot {
            self.issuer.params.blind_price
        } else {
            self.issuer.params.normal_price
        };
        let value = Value::new(amount);
        Output::new(address.into(), value)
    }

    pub fn mint(&self) -> anyhow::Result<Transaction<ReadyForSigning>> {
        let mut tx = Transaction::build(&self.protocol_parameters, &self.utxos(), |transaction| {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards");
            let upper_bound = now + Duration::from_secs(60 * 20);
            let upper_slot =
                SlotBound::Exclusive(self.protocol_parameters.posix_to_slot(upper_bound));

            let inputs = self
                .wallet
                .keys()
                .map(|x| (x.clone(), None))
                .chain(iter::once((
                    self.issuer.utxo.0.clone(),
                    Some(issuer::spend_redeemer()),
                )))
                .collect::<Vec<_>>();
            let collaterals = self
                .wallet
                .keys()
                .map(|x| x.clone())
                .collect::<Vec<Input>>();
            let outputs = vec![
                self.issuer.cont_output()?,
                self.treasury_output(&upper_bound),
            ];
            transaction
                .with_inputs(inputs)
                .with_collaterals(collaterals)
                .with_reference_inputs(vec![self.issuer.reference.0.clone()])
                .with_outputs(outputs)
                .with_mint(self.issuer.mint_value())
                .with_validity_interval(SlotBound::None, upper_slot)
                .with_change_strategy(ChangeStrategy::as_last_output(self.wallet_address().into()))
                .ok()
        })?;
        tx.sign(self.config.wallet.clone());
        Ok(tx)
    }

    pub fn wallet_address(&self) -> Address<kind::Shelley> {
        let wallet_cred =
            Credential::from_key(Hash::<28>::new(&VerificationKey::from(&self.config.wallet)));
        Address::<kind::Shelley>::new(self.config.network_id, wallet_cred)
    }
}

impl fmt::Display for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "=== App State (Network: {:?}) ===", self.network_id)?;
        writeln!(f, "{}", self.issuer)?;
        writeln!(f, "Wallet:")?;
        writeln!(f, "  - UTXO Count: {}", self.wallet.len())?;
        writeln!(
            f,
            "  - UTXO Count: {}",
            self.wallet.iter().fold(Value::new(0), |acc, curr| {
                let mut tmp = acc.clone();
                tmp.add(curr.1.value());
                tmp
            })
        )?;

        // Optional: show first few entries or total balance calculation
        if let Some((input, _)) = self.wallet.iter().next() {
            writeln!(f, "  - Representative Input: {}", input)?;
        }

        Ok(())
    }
}
