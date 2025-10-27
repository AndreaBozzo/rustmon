//! Core data structures for Pokemon-like creatures and moves.
//!
//! This module defines the fundamental building blocks of the game:
//! - Species: Base stats and characteristics of creatures
//! - Move: Attacks that creatures can use
//! - MoveType: Type system for damage calculation

use serde::{Deserialize, Serialize};

/// Represents an attack move that a creature can use in battle.
///
/// # Examples
///
/// ```
/// use rustmon::data::{Move, MoveType};
///
/// let ember = Move {
///     name: "Ember".to_string(),
///     power: 40,
///     accuracy: 1.0,
///     move_type: MoveType::Fire,
///     category: "Special".to_string(),
/// };
/// ```
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Move {
    /// Name of the move (e.g., "Ember", "Tackle")
    pub name: String,
    /// Base power of the move (0-250 typically)
    pub power: u32,
    /// Accuracy as a decimal (0.0-1.0, where 1.0 = 100%)
    pub accuracy: f32,
    /// Elemental type of the move
    pub move_type: MoveType,
    /// Category of the move: "Physical", "Special", or "Status"
    pub category: String,
}

/// Represents the base characteristics of a creature species.
///
/// Contains all the unchanging information about a species,
/// such as base stats, types, and evolution chain.
///
/// # Examples
///
/// ```
/// use rustmon::data::{Species, MoveType};
///
/// let charmander = Species {
///     name: "Charmander".to_string(),
///     base_hp: 39,
///     base_attack: 52,
///     base_defense: 43,
///     base_speed: 65,
///     types: vec![MoveType::Fire],
///     abilities: vec!["Blaze".to_string()],
///     evolution_chain: vec!["Charmeleon".to_string(), "Charizard".to_string()],
/// };
/// ```
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Species {
    /// Name of the species (e.g., "Charmander")
    pub name: String,
    /// Base HP (Hit Points) stat
    pub base_hp: u32,
    /// Base Attack stat
    pub base_attack: u32,
    /// Base Defense stat
    pub base_defense: u32,
    /// Base Speed stat (determines turn order)
    pub base_speed: u32,
    /// Elemental types of this species (can have 1 or 2 types)
    pub types: Vec<MoveType>,
    /// Special abilities this species can have
    pub abilities: Vec<String>,
    /// Names of evolved forms in order
    pub evolution_chain: Vec<String>,
}

/// The 18 elemental types in the Pokemon-like type system.
///
/// Each type has strengths and weaknesses against other types,
/// which affects damage calculation in battles.
///
/// # Type Effectiveness Examples
///
/// - Fire is super effective (2x) against Grass, Ice, Bug, Steel
/// - Water is super effective against Fire, Ground, Rock
/// - Electric has no effect (0x) against Ground
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum MoveType {
    /// Normal type - balanced, no particular strengths or weaknesses
    Normal,
    /// Fire type - strong against Grass, Ice, Bug, Steel
    Fire,
    /// Water type - strong against Fire, Ground, Rock
    Water,
    /// Grass type - strong against Water, Ground, Rock
    Grass,
    /// Electric type - strong against Water, Flying; immune to Ground
    Electric,
    /// Ice type - strong against Grass, Ground, Flying, Dragon
    Ice,
    /// Fighting type - strong against Normal, Ice, Rock, Dark, Steel
    Fighting,
    /// Poison type - strong against Grass, Fairy
    Poison,
    /// Ground type - strong against Fire, Electric, Poison, Rock, Steel
    Ground,
    /// Flying type - strong against Grass, Fighting, Bug
    Flying,
    /// Psychic type - strong against Fighting, Poison
    Psychic,
    /// Bug type - strong against Grass, Psychic, Dark
    Bug,
    /// Rock type - strong against Fire, Ice, Flying, Bug
    Rock,
    /// Ghost type - strong against Psychic, Ghost; immune to Normal/Fighting
    Ghost,
    /// Dragon type - strong against Dragon
    Dragon,
    /// Dark type - strong against Psychic, Ghost
    Dark,
    /// Steel type - strong against Ice, Rock, Fairy
    Steel,
    /// Fairy type - strong against Fighting, Dragon, Dark
    Fairy,
}
