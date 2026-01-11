use anyhow::Result;

use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, produce_stringified_satples, Satple};

#[derive(Serialize, Deserialize)]
pub struct Sitple {
    strings: Vec<Satple<String>>,
    u8s: Vec<Satple<u8>>,
    u128s: Vec<Satple<String>>,
}

pub fn produce_sitple() -> Result<Sitple> {
    let strings: Vec<String> = vec!["", "Bob", "Harry and Bob"]
        .into_iter()
        .map(|x| x.to_string())
        .collect();

    let strings = produce_satples(strings)?;
    let u8s = produce_satples(vec![0, 1, 255])?;
    let u128s = produce_stringified_satples(vec![0, 255, u128::MAX])?;

    Ok(Sitple {
        strings,
        u8s,
        u128s,
    })
}
