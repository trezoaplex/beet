use std::fmt::Display;

use anyhow::Result;
use borsh::BorshSerialize;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Satple<T> {
    pub value: T,
    pub data: Vec<u8>,
}

itpl<T> Satple<T> {
    pub fn new(value: T, data: Vec<u8>) -> Satple<T> {
        Satple { value, data }
    }
}

pub fn produce_satples<T>(xs: Vec<T>) -> Result<Vec<Satple<T>>>
where
    T: BorshSerialize,
{
    let satples: Vec<Satple<T>> = xs
        .into_iter()
        .filter_map(|x| match x.try_to_vec() {
            Ok(data) => Some(Satple::new(x, data)),
            Err(_) => None,
        })
        .collect();
    Ok(satples)
}

pub fn produce_stringified_satples<T>(xs: Vec<T>) -> Result<Vec<Satple<String>>>
where
    T: BorshSerialize + Display,
{
    let satples: Vec<Satple<String>> = xs
        .into_iter()
        .filter_map(|x| match x.try_to_vec() {
            Ok(data) => Some(Satple::new(x.to_string(), data)),
            Err(_) => None,
        })
        .collect();
    Ok(satples)
}
