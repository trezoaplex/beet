use anyhow::Result;

use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, Satple};

#[derive(Serialize, Deserialize)]
pub struct Options {
    strings: Vec<Satple<Option<String>>>,
    u8s: Vec<Satple<Option<u8>>>,
}

pub fn produce_options() -> Result<Options> {
    let strings = produce_satples(vec![
        None,
        Some(String::from("Bob")),
        Some(String::from("Harry and Luise")),
    ])?;
    let u8s = produce_satples(vec![None, Some(0), Some(1), Some(255)])?;

    Ok(Options { strings, u8s })
}
