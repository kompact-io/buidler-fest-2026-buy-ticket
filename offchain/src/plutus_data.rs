use cardano_tx_builder::{Credential, Hash, PlutusData};

pub fn option_from_plutus_data<'a>(
    data: &'a PlutusData<'a>,
) -> anyhow::Result<Option<PlutusData<'a>>> {
    let (idx, fields) = data.as_constr().ok_or(anyhow::anyhow!("Expected constr"))?;
    let fields = fields.collect::<Vec<_>>();
    if idx == 0 {
        let [field] = <[PlutusData<'a>; 1]>::try_from(fields)
            .map_err(|_e| anyhow::anyhow!("Wrong length"))?;
        Ok(Some(field))
    } else if idx == 1 {
        if fields.len() == 0 {
            Ok(None)
        } else {
            Err(anyhow::anyhow!("Expected empty fields"))
        }
    } else {
        Err(anyhow::anyhow!("Unknown tag"))
    }
}

pub fn credential_from_plutus_data<'a>(data: &'a PlutusData<'a>) -> anyhow::Result<Credential> {
    let (idx, fields) = data.as_constr().ok_or(anyhow::anyhow!("Expected constr"))?;
    let fields = fields.collect::<Vec<_>>();
    if idx == 0 {
        let [field] = <[PlutusData<'a>; 1]>::try_from(fields)
            .map_err(|_e| anyhow::anyhow!("Wrong length"))?;
        let bytes =
            <[u8; 28]>::try_from(field.as_bytes().ok_or(anyhow::anyhow!("Expected bytes"))?)?;
        Ok(Credential::from_key(Hash::<28>::from(bytes)))
    } else if idx == 1 {
        let [field] = <[PlutusData<'a>; 1]>::try_from(fields)
            .map_err(|_e| anyhow::anyhow!("Wrong length"))?;
        let bytes =
            <[u8; 28]>::try_from(field.as_bytes().ok_or(anyhow::anyhow!("Expected bytes"))?)?;
        Ok(Credential::from_script(Hash::<28>::from(bytes)))
    } else {
        Err(anyhow::anyhow!("Unknown tag"))
    }
}

pub fn address_from_plutus_data<'a>(
    data: &'a PlutusData<'a>,
) -> anyhow::Result<(Credential, Option<Credential>)> {
    let data = data
        .as_constr()
        .ok_or(anyhow::anyhow!("Expected constr"))?
        .1
        .collect::<Vec<_>>();
    let [payment, delegation] =
        <[PlutusData<'a>; 2]>::try_from(data).map_err(|_e| anyhow::anyhow!("wrong length"))?;
    let payment = credential_from_plutus_data(&payment)?;
    match option_from_plutus_data(&delegation)? {
        None => Ok((payment, None)),
        Some(delegation) => {
            let delegation =
                option_from_plutus_data(&delegation)?.expect("Hacked extract of `Referenced`");
            let delegation = credential_from_plutus_data(&delegation)?;
            Ok((payment, Some(delegation)))
        }
    }
}

pub fn asset_from_plutus_data<'a>(data: &'a PlutusData<'a>) -> anyhow::Result<(Hash<28>, Vec<u8>)> {
    let data = data
        .as_constr()
        .ok_or(anyhow::anyhow!("Expected constr"))?
        .1
        .collect::<Vec<_>>();
    let [hash, name] =
        <[PlutusData<'a>; 2]>::try_from(data).map_err(|_e| anyhow::anyhow!("wrong length"))?;
    let hash = Hash::<28>::from(<[u8; 28]>::try_from(
        hash.as_bytes().ok_or(anyhow::anyhow!("Expected bytes"))?,
    )?);
    let name = name
        .as_bytes()
        .ok_or(anyhow::anyhow!("Expected bytes"))?
        .to_vec();
    Ok((hash, name))
}

pub fn u64_from_plutus_data<'a>(data: &'a PlutusData<'a>) -> anyhow::Result<u64> {
    data.as_integer::<u64>()
        .ok_or(anyhow::anyhow!("Expected int"))
}
