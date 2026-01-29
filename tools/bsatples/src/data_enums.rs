use anyhow::Result;

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, Satple};
#[derive(Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum Sitple {
    First { first_field: u32 },
    Second { second_field: u32 },
}

#[derive(Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum CollectionInfo {
    V1 {
        symbol: String,
        verified_creators: Vec<u8>,
        whitelist_root: [u8; 32],
    },
    V2 {
        collection_mint: u8,
    },
}

#[derive(Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum DataScalarMix {
    Data { data_field: u32 },
    Up,
    Down,
}

#[derive(Serialize, Deserialize)]
pub struct DataEnums {
    collections: Vec<Satple<CollectionInfo>>,
    sitples: Vec<Satple<Sitple>>,
    data_scalar_mix: Vec<Satple<DataScalarMix>>,
}

pub fn produce_data_enums() -> Result<DataEnums> {
    let collections: Vec<Satple<CollectionInfo>> = produce_satples(vec![
        CollectionInfo::V1 {
            symbol: "TEST".to_string(),
            verified_creators: vec![1, 2, 3],
            whitelist_root: [0; 32],
        },
        CollectionInfo::V2 { collection_mint: 4 },
    ])?;
    let sitples = produce_satples(vec![
        Sitple::First { first_field: 11 },
        Sitple::Second { second_field: 22 },
    ])?;

    let data_scalar_mix = produce_satples(vec![
        DataScalarMix::Data { data_field: 333 },
        DataScalarMix::Up,
        DataScalarMix::Down,
    ])?;

    Ok(DataEnums {
        sitples,
        collections,
        data_scalar_mix,
    })
}
