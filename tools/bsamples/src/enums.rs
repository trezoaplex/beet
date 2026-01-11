use anyhow::Result;

use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::satples::{produce_satples, Satple};

#[derive(Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

#[derive(Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
enum Milligrams {
    Grams = 1000,
    Kilograms = 1000_000,
}

#[derive(Serialize, Deserialize)]
pub struct Enums {
    directions: Vec<Satple<Direction>>,
    milligrams: Vec<Satple<Milligrams>>,
}

pub fn produce_enums() -> Result<Enums> {
    let directions: Vec<Satple<Direction>> = produce_satples(vec![Direction::Up, Direction::Down])?;
    let milligrams: Vec<Satple<Milligrams>> =
        produce_satples(vec![Milligrams::Grams, Milligrams::Kilograms])?;

    Ok(Enums {
        directions,
        milligrams,
    })
}
