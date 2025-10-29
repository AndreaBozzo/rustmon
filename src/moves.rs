//! Move definitions and attack mechanics.
//!
//! This module defines the attacks that Pokemon can use in battle.

use crate::types::PokemonType;
use serde::{Deserialize, Serialize};

/// Represents an attack move that a Pokemon can use in battle.
///
/// # Examples
///
/// ```
/// use rustmon::moves::Move;
/// use rustmon::types::PokemonType;
///
/// let ember = Move {
///     name: "Ember".to_string(),
///     power: 40,
///     accuracy: 1.0,
///     move_type: PokemonType::Fire,
///     category: MoveCategory::Special,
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
    pub move_type: PokemonType,
    /// Category of the move: Physical, Special, or Status
    pub category: MoveCategory,
}

/// The category of a move, determining how damage is calculated.
///
/// - Physical moves use the attacker's Attack stat and defender's Defense
/// - Special moves use the attacker's Special Attack and defender's Special Defense
/// - Status moves don't deal direct damage
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveCategory {
    /// Uses Attack vs Defense
    Physical,
    /// Uses Special Attack vs Special Defense
    Special,
    /// Inflicts status conditions, doesn't deal damage
    Status,
}
