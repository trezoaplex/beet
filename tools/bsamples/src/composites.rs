use anyhow::Result;

use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, Satple};

#[derive(Serialize, Deserialize)]
pub struct Composites {
    vec_opt_u8s: Vec<Satple<Vec<Option<u8>>>>,
    opt_vec_u8s: Vec<Satple<Option<Vec<u8>>>>,
}

pub fn produce_composites() -> Result<Composites> {
    let vec_opt_u8s = produce_satples(vec![vec![], vec![None], vec![None, Some(5), Some(7)]])?;
    let opt_vec_u8s = produce_satples(vec![Some(vec![]), None, Some(vec![5, 7])])?;

    Ok(Composites {
        vec_opt_u8s,
        opt_vec_u8s,
    })
}
