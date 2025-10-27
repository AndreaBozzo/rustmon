use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Move {
    pub name: String,
    pub power: u32,
    pub accuracy: f32,
    pub move_type: MoveType,
    pub category: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Species {
    pub name: String,
    pub base_hp: u32,
    pub base_attack: u32,
    pub base_defense: u32,
    pub base_speed: u32,
    pub types: Vec<MoveType>,
    pub abilities: Vec<String>,
    pub evolution_chain: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum MoveType {
    Normal,
    Fire,
    Water,
    Grass,
    Electric,
    Ice,
    Fighting,
    Poison,
    Ground,
    Flying,
    Psychic,
    Bug,
    Rock,
    Ghost,
    Dragon,
    Dark,
    Steel,
    Fairy,
}
