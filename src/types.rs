//! Pokemon type system and type effectiveness calculations.
//!
//! This module defines the 18 elemental types and their interactions.

use serde::{Deserialize, Serialize};

/// The 18 elemental types in the Pokemon type system.
///
/// Each type has strengths and weaknesses against other types,
/// which affects damage calculation in battles.
///
/// # Examples
///
/// ```
/// use rustmon::types::PokemonType;
///
/// let fire = PokemonType::Fire;
/// let water = PokemonType::Water;
///
/// // Fire is not very effective against Water
/// assert_eq!(fire.effectiveness_against(water), 0.5);
/// ```
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PokemonType {
    /// Normal type - balanced, no particular strengths or weaknesses
    Normal,
    /// Fire type - strong against Grass, Ice, Bug, Steel
    Fire,
    /// Water type - strong against Fire, Ground, Rock
    Water,
    /// Grass type - strong against Water, Ground, Rock
    Grass,
    /// Electric type - strong against Water, Flying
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
    /// Ghost type - strong against Psychic, Ghost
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

impl PokemonType {
    /// Calculates type effectiveness multiplier for damage calculation.
    ///
    /// Returns a multiplier based on how effective this type is against
    /// the defending type.
    ///
    /// # Arguments
    ///
    /// * `defender` - The type being attacked
    ///
    /// # Returns
    ///
    /// - `2.0` = Super effective (attacker has advantage)
    /// - `1.0` = Normal effectiveness
    /// - `0.5` = Not very effective (attacker has disadvantage)
    /// - `0.0` = No effect (immunity)
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::types::PokemonType;
    ///
    /// // Fire is super effective against Grass
    /// assert_eq!(PokemonType::Fire.effectiveness_against(PokemonType::Grass), 2.0);
    ///
    /// // Water is not very effective against Water
    /// assert_eq!(PokemonType::Water.effectiveness_against(PokemonType::Water), 0.5);
    ///
    /// // Electric has no effect on Ground
    /// assert_eq!(PokemonType::Electric.effectiveness_against(PokemonType::Ground), 0.0);
    /// ```
    pub fn effectiveness_against(self, defender: PokemonType) -> f32 {
        use PokemonType::*;

        match (self, defender) {
            // Super effective (2.0x)
            (Fire, Grass | Ice | Bug | Steel) => 2.0,
            (Water, Fire | Ground | Rock) => 2.0,
            (Grass, Water | Ground | Rock) => 2.0,
            (Electric, Water | Flying) => 2.0,
            (Ice, Grass | Ground | Flying | Dragon) => 2.0,
            (Fighting, Normal | Ice | Rock | Dark | Steel) => 2.0,
            (Poison, Grass | Fairy) => 2.0,
            (Ground, Fire | Electric | Poison | Rock | Steel) => 2.0,
            (Flying, Grass | Fighting | Bug) => 2.0,
            (Psychic, Fighting | Poison) => 2.0,
            (Bug, Grass | Psychic | Dark) => 2.0,
            (Rock, Fire | Ice | Flying | Bug) => 2.0,
            (Ghost, Psychic | Ghost) => 2.0,
            (Dragon, Dragon) => 2.0,
            (Dark, Psychic | Ghost) => 2.0,
            (Steel, Ice | Rock | Fairy) => 2.0,
            (Fairy, Fighting | Dragon | Dark) => 2.0,

            // Not very effective (0.5x)
            (Fire, Fire | Water | Rock | Dragon) => 0.5,
            (Water, Water | Grass | Dragon) => 0.5,
            (Grass, Fire | Grass | Poison | Flying | Bug | Dragon | Steel) => 0.5,
            (Electric, Electric | Grass | Dragon) => 0.5,
            (Ice, Fire | Water | Ice | Steel) => 0.5,
            (Fighting, Poison | Flying | Psychic | Bug | Fairy) => 0.5,
            (Poison, Poison | Ground | Rock | Ghost) => 0.5,
            (Ground, Grass | Bug) => 0.5,
            (Flying, Electric | Rock | Steel) => 0.5,
            (Psychic, Psychic | Steel) => 0.5,
            (Bug, Fire | Fighting | Poison | Flying | Ghost | Steel | Fairy) => 0.5,
            (Rock, Fighting | Ground | Steel) => 0.5,
            (Ghost, Dark) => 0.5,
            (Dragon, Steel) => 0.5,
            (Dark, Fighting | Dark | Fairy) => 0.5,
            (Steel, Fire | Water | Electric | Steel) => 0.5,
            (Fairy, Fire | Poison | Steel) => 0.5,

            // No effect (0.0x)
            (Normal | Fighting, Ghost) => 0.0,
            (Ghost, Normal) => 0.0,
            (Electric, Ground) => 0.0,
            (Poison, Steel) => 0.0,
            (Ground, Flying) => 0.0,
            (Psychic, Dark) => 0.0,
            (Dragon, Fairy) => 0.0,

            // Normal effectiveness (1.0x)
            _ => 1.0,
        }
    }
}
