use anyhow::Result;

use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, Satple};

#[derive(Serialize, Deserialize)]
pub struct Options {
    strings: Vec<Satple<Vec<String>>>,
    u8s: Vec<Satple<Vec<u8>>>,
}

pub fn produce_vecs() -> Result<Options> {
    let strings = produce_satples(vec![
        vec![],
        vec![String::from("")],
        vec![String::from("Bob")],
        vec![String::from("Bob"), String::from("Harry and Luise")],
    ])?;
    let u8s = produce_satples(vec![vec![], vec![0], vec![0, 1, 255]])?;

    Ok(Options { strings, u8s })
}
