//! Pokemon data structures and implementations.
//!
//! This module defines the Pokemon struct and its implementations,
//! including the Battler trait for combat mechanics.

use crate::moves::Move;
use crate::traits::Battler;
use crate::types::PokemonType;
use serde::{Deserialize, Serialize};

/// Represents a Pokemon with its stats and current battle state.
///
/// This struct combines species information (name, types, base stats)
/// with current battle state (current HP, known moves).
///
/// # Examples
///
/// ```
/// use rustmon::pokemon::Pokemon;
/// use rustmon::types::PokemonType;
/// use rustmon::moves::{Move, MoveCategory};
///
/// let mut charmander = Pokemon::new(
///     "Charmander".to_string(),
///     39,  // HP
///     52,  // Attack
///     43,  // Defense
///     65,  // Speed
///     vec![PokemonType::Fire],
/// );
///
/// let ember = Move {
///     name: "Ember".to_string(),
///     power: 40,
///     accuracy: 1.0,
///     move_type: PokemonType::Fire,
///     category: MoveCategory::Special,
/// };
///
/// charmander.learn_move(ember);
/// ```
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pokemon {
    /// Name of the Pokemon
    pub name: String,
    /// Current HP during battle
    pub current_hp: u32,
    /// Maximum HP (base stat)
    pub max_hp: u32,
    /// Attack stat
    pub attack: u32,
    /// Defense stat
    pub defense: u32,
    /// Speed stat (determines turn order)
    pub speed: u32,
    /// Elemental types (can have 1 or 2)
    pub types: Vec<PokemonType>,
    /// Moves this Pokemon knows (typically 1-4)
    pub moves: Vec<Move>,
}

impl Pokemon {
    /// Creates a new Pokemon with the given stats.
    ///
    /// The Pokemon starts with full HP equal to max_hp and no moves.
    ///
    /// # Arguments
    ///
    /// * `name` - The Pokemon's name
    /// * `hp` - Maximum HP stat
    /// * `attack` - Attack stat
    /// * `defense` - Defense stat
    /// * `speed` - Speed stat
    /// * `types` - Vector of 1 or 2 types
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::pokemon::Pokemon;
    /// use rustmon::types::PokemonType;
    ///
    /// let pikachu = Pokemon::new(
    ///     "Pikachu".to_string(),
    ///     35, 55, 40, 90,
    ///     vec![PokemonType::Electric],
    /// );
    ///
    /// assert_eq!(pikachu.current_hp, 35);
    /// assert_eq!(pikachu.max_hp, 35);
    /// ```
    pub fn new(
        name: String,
        hp: u32,
        attack: u32,
        defense: u32,
        speed: u32,
        types: Vec<PokemonType>,
    ) -> Self {
        Self {
            name,
            current_hp: hp,
            max_hp: hp,
            attack,
            defense,
            speed,
            types,
            moves: Vec::new(),
        }
    }

    /// Teaches this Pokemon a new move.
    ///
    /// In a full implementation, this would limit moves to 4.
    ///
    /// # Arguments
    ///
    /// * `move_` - The move to learn
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::pokemon::Pokemon;
    /// use rustmon::types::PokemonType;
    /// use rustmon::moves::{Move, MoveCategory};
    ///
    /// let mut pokemon = Pokemon::new(
    ///     "Charmander".to_string(),
    ///     39, 52, 43, 65,
    ///     vec![PokemonType::Fire],
    /// );
    ///
    /// let ember = Move {
    ///     name: "Ember".to_string(),
    ///     power: 40,
    ///     accuracy: 1.0,
    ///     move_type: PokemonType::Fire,
    ///     category: MoveCategory::Special,
    /// };
    ///
    /// pokemon.learn_move(ember);
    /// assert_eq!(pokemon.moves.len(), 1);
    /// ```
    pub fn learn_move(&mut self, move_: Move) {
        // In a full implementation, limit to 4 moves
        if self.moves.len() < 4 {
            self.moves.push(move_);
        }
    }

    /// Restores HP to this Pokemon.
    ///
    /// # Arguments
    ///
    /// * `amount` - The amount of HP to restore
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::pokemon::Pokemon;
    /// use rustmon::types::PokemonType;
    /// use rustmon::traits::Battler;
    ///
    /// let mut pokemon = Pokemon::new(
    ///     "Pikachu".to_string(),
    ///     35, 55, 40, 90,
    ///     vec![PokemonType::Electric],
    /// );
    ///
    /// pokemon.take_damage(20);
    /// assert_eq!(pokemon.current_hp, 15);
    ///
    /// pokemon.heal(10);
    /// assert_eq!(pokemon.current_hp, 25);
    ///
    /// pokemon.heal(100);  // Can't exceed max HP
    /// assert_eq!(pokemon.current_hp, 35);
    /// ```
    pub fn heal(&mut self, amount: u32) {
        self.current_hp = (self.current_hp + amount).min(self.max_hp);
    }
}

impl Battler for Pokemon {
    fn name(&self) -> &str {
        &self.name
    }

    fn current_hp(&self) -> u32 {
        self.current_hp
    }

    fn max_hp(&self) -> u32 {
        self.max_hp
    }

    fn attack_stat(&self) -> u32 {
        self.attack
    }

    fn defense_stat(&self) -> u32 {
        self.defense
    }

    fn battle_type(&self) -> PokemonType {
        self.types[0]
    }

    fn types(&self) -> Vec<PokemonType> {
        self.types.clone()
    }

    fn take_damage(&mut self, damage: u32) {
        self.current_hp = self.current_hp.saturating_sub(damage);
    }
}
