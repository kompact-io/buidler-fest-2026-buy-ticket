use std::collections::BTreeMap;

use cardano_tx_builder::{Credential, Datum, Hash, Input, Output, PlutusData, constr};

use crate::plutus_data::{address_from_plutus_data, asset_from_plutus_data, u64_from_plutus_data};

#[derive(Debug, Clone)]
pub struct IssuerParams {
    // aka admin_token. Represents the asset class of the beacon token.
    pub beacon: (Hash<28>, Vec<u8>),
    // Ticket price prior to switch slot
    pub blind_price: u64,
    // Ticket price after to switch slot
    pub normal_price: u64,
    // Posix time after which the price changes.
    pub switch_slot: u64,
    // Address of treasury
    pub treasury: (Credential, Option<Credential>),
    // Max number of tickets.
    pub max_tickets: u64,
}

impl IssuerParams {
    pub fn from_extract<'a>(data: Vec<PlutusData<'a>>) -> anyhow::Result<Self> {
        let [x0, x1, x2, x3, x4, x5] =
            <[PlutusData<'a>; 6]>::try_from(data).map_err(|_e| anyhow::anyhow!("wrong length"))?;
        let beacon = asset_from_plutus_data(&x0)?;
        let blind_price = u64_from_plutus_data(&x1)?;
        let normal_price = u64_from_plutus_data(&x2)?;
        let switch_slot = u64_from_plutus_data(&x3)?;
        let treasury = address_from_plutus_data(&x4)?;
        let max_tickets = u64_from_plutus_data(&x5)?;
        Ok(Self {
            beacon,
            blind_price,
            normal_price,
            switch_slot,
            treasury,
            max_tickets,
        })
    }
}

use std::fmt;

impl fmt::Display for IssuerParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Beacon: {}.{}\nPrice: {} -> {} (at slot {})\nMax Tickets: {}",
            hex::encode(self.beacon.0),
            String::from_utf8_lossy(&self.beacon.1),
            self.blind_price,
            self.normal_price,
            self.switch_slot,
            self.max_tickets
        )
    }
}

pub fn spend_redeemer() -> PlutusData<'static> {
    constr!(0)
}

pub fn mint_redeemer() -> PlutusData<'static> {
    constr!(0)
}

#[derive(Debug, Clone)]
pub struct IssuerState {
    pub reference: (Input, Output),
    pub hash: Hash<28>,
    pub params: IssuerParams,
    pub utxo: (Input, Output),
    // Ticket counter
    pub cnt: u64,
}

impl IssuerState {
    pub fn new(
        reference: (Input, Output),
        params: IssuerParams,
        utxo: (Input, Output),
    ) -> anyhow::Result<Self> {
        let script = reference
            .1
            .script()
            .ok_or(anyhow::anyhow!("Expected script"))?;
        let hash = Hash::<28>::from(script);
        let Datum::Inline(data) = utxo.1.datum().ok_or(anyhow::anyhow!("Expected datum"))? else {
            return Err(anyhow::anyhow!("Expected inline"));
        };
        let (idx, fields) = data.as_constr().ok_or(anyhow::anyhow!("Expected constr"))?;
        if idx != 0 {
            return Err(anyhow::anyhow!("Expected idx 1"));
        }
        let [data] = <[PlutusData; 1]>::try_from(fields.collect::<Vec<_>>())
            .map_err(|_| anyhow::anyhow!("Expected len 1"))?;
        let cnt = u64_from_plutus_data(&data)?;
        Ok(Self {
            reference,
            hash,
            params,
            utxo,
            cnt,
        })
    }

    pub fn cont_output(&self) -> anyhow::Result<Output> {
        // FIXME :: Should handle ada correctly
        Ok(
            Output::new(self.utxo.1.address().clone(), self.utxo.1.value().clone())
                .with_datum(constr!(0, self.next_cnt()?)),
        )
    }

    pub fn next_cnt(&self) -> anyhow::Result<u64> {
        let cnt = self.cnt + 1;
        if cnt >= self.params.max_tickets {
            return Err(anyhow::anyhow!("Exceeds max tickets"));
        }
        Ok(cnt)
    }

    pub fn mint_value<'a>(&self) -> BTreeMap<(Hash<28>, PlutusData<'a>), BTreeMap<Vec<u8>, i64>> {
        let token_name = format!("TICKET{}", self.cnt).into_bytes();
        let mint = [(
            (self.hash, mint_redeemer()),
            [(token_name, 1)].into_iter().collect::<BTreeMap<_, _>>(),
        )]
        .into_iter()
        .collect::<BTreeMap<_, _>>();
        mint
    }
}

impl fmt::Display for IssuerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Issuer Status:")?;
        writeln!(f, "  - Hash: {}", self.hash)?;
        writeln!(
            f,
            "  - Tickets Issued: {}/{}",
            self.cnt, self.params.max_tickets
        )?;
        writeln!(f, "  - Parameters: {}", self.params)?;
        Ok(())
    }
}
