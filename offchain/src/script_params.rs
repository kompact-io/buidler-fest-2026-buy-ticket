use std::rc::Rc;

use cardano_tx_builder::PlutusData;
use uplc::ast::{Constant, DeBruijn, Program, Term};

pub fn extract_params<'a>(script: &'a [u8]) -> Vec<PlutusData<'a>> {
    let mut buf = vec![];
    let program = Program::<DeBruijn>::from_cbor(script, &mut buf)
        .map_err(|e| format!("Flat decoding error: {:?}", e))
        .unwrap();
    let mut params = Vec::new();
    let mut current_term: Term<DeBruijn> = program.term;

    while let Term::Apply { function, argument } = current_term {
        let Term::Constant(c) = argument.as_ref() else {
            panic!("Expect term constant");
        };
        let Constant::Data(data) = c.as_ref() else {
            panic!("Expect constant data");
        };
        params.push(data.clone());
        current_term = Rc::try_unwrap(function).unwrap();
    }

    params.reverse();
    params.into_iter().map(PlutusData::from).collect()
}
