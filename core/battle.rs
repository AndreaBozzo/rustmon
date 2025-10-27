//! Battle system and damage calculation logic.
//!
//! This module handles the combat mechanics, including:
//! - Creating battle-ready creatures from species
//! - Calculating damage based on moves and type effectiveness
//! - Managing HP during combat

use crate::data::{Move, Species, MoveType};

/// A creature instance in battle with its current state.
///
/// Unlike `Species` which represents the base template,
/// `BattleCreature` tracks the creature's current HP and
/// moves during an active battle.
///
/// # Examples
///
/// ```
/// use rustmon::battle::BattleCreature;
/// use rustmon::data::{Species, Move, MoveType};
///
/// let species = Species {
///     name: "Pikachu".to_string(),
///     base_hp: 35,
///     base_attack: 55,
///     base_defense: 40,
///     base_speed: 90,
///     types: vec![MoveType::Electric],
///     abilities: vec!["Static".to_string()],
///     evolution_chain: vec!["Raichu".to_string()],
/// };
///
/// let thunderbolt = Move {
///     name: "Thunderbolt".to_string(),
///     power: 90,
///     accuracy: 1.0,
///     move_type: MoveType::Electric,
///     category: "Special".to_string(),
/// };
///
/// let pikachu = BattleCreature::new(species, vec![thunderbolt]);
/// assert_eq!(pikachu.current_hp, 35);
/// ```
#[derive(Clone, Debug)]
pub struct BattleCreature {
    /// Base species information (name, base stats, types, etc.)
    pub species: Species,
    /// Current HP during battle (starts at species.base_hp)
    pub current_hp: u32,
    /// List of moves this creature knows (typically 1-4 moves)
    pub moves: Vec<Move>,
}

impl BattleCreature {
    /// Creates a new battle creature from a species and moveset.
    ///
    /// The creature starts with full HP equal to its species' base HP.
    ///
    /// # Arguments
    ///
    /// * `species` - The base species template
    /// * `moves` - Vector of moves this creature knows
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::battle::BattleCreature;
    /// use rustmon::data::{Species, Move, MoveType};
    ///
    /// let species = Species {
    ///     name: "Squirtle".to_string(),
    ///     base_hp: 44,
    ///     base_attack: 48,
    ///     base_defense: 65,
    ///     base_speed: 43,
    ///     types: vec![MoveType::Water],
    ///     abilities: vec!["Torrent".to_string()],
    ///     evolution_chain: vec!["Wartortle".to_string(), "Blastoise".to_string()],
    /// };
    ///
    /// let water_gun = Move {
    ///     name: "Water Gun".to_string(),
    ///     power: 40,
    ///     accuracy: 1.0,
    ///     move_type: MoveType::Water,
    ///     category: "Special".to_string(),
    /// };
    ///
    /// let squirtle = BattleCreature::new(species, vec![water_gun]);
    /// assert_eq!(squirtle.current_hp, 44);
    /// ```
    pub fn new(species: Species, moves: Vec<Move>) -> Self {
        let current_hp = species.base_hp;
        Self {
            species,
            current_hp,
            moves,
        }
    }

    /// Performs an attack on a target creature.
    ///
    /// Damage is calculated based on the move's power and type effectiveness.
    /// The target's HP is reduced using saturating subtraction (won't go below 0).
    ///
    /// # Arguments
    ///
    /// * `target` - The creature being attacked (mutable reference)
    /// * `move_` - The move being used
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::battle::BattleCreature;
    /// use rustmon::data::{Species, Move, MoveType};
    ///
    /// // Create attacker (Fire type)
    /// let charmander_species = Species {
    ///     name: "Charmander".to_string(),
    ///     base_hp: 39,
    ///     base_attack: 52,
    ///     base_defense: 43,
    ///     base_speed: 65,
    ///     types: vec![MoveType::Fire],
    ///     abilities: vec!["Blaze".to_string()],
    ///     evolution_chain: vec![],
    /// };
    ///
    /// let ember = Move {
    ///     name: "Ember".to_string(),
    ///     power: 40,
    ///     accuracy: 1.0,
    ///     move_type: MoveType::Fire,
    ///     category: "Special".to_string(),
    /// };
    ///
    /// let mut attacker = BattleCreature::new(charmander_species, vec![ember.clone()]);
    ///
    /// // Create target (Grass type - weak to Fire)
    /// let bulbasaur_species = Species {
    ///     name: "Bulbasaur".to_string(),
    ///     base_hp: 45,
    ///     base_attack: 49,
    ///     base_defense: 49,
    ///     base_speed: 45,
    ///     types: vec![MoveType::Grass],
    ///     abilities: vec!["Overgrow".to_string()],
    ///     evolution_chain: vec![],
    /// };
    ///
    /// let mut target = BattleCreature::new(bulbasaur_species, vec![]);
    ///
    /// let initial_hp = target.current_hp;
    /// attacker.attack(&mut target, &ember);
    ///
    /// // Fire is super effective against Grass (2x damage)
    /// assert!(target.current_hp < initial_hp);
    /// ```
    pub fn attack(&mut self, target: &mut BattleCreature, move_: &Move) {
        let damage = (move_.power as f32 * self.attack_multiplier(target, move_)) as i32;
        if damage > 0 {
            target.current_hp = target.current_hp.saturating_sub(damage as u32);
        }
    }

    /// Calculates the damage multiplier based on type effectiveness.
    ///
    /// Multiplies the effectiveness of the move's type against each of
    /// the target's types. For dual-type creatures, both type matchups
    /// are considered.
    ///
    /// # Returns
    ///
    /// - `2.0` = Super effective
    /// - `1.0` = Normal damage
    /// - `0.5` = Not very effective
    /// - `0.0` = No effect
    /// - For dual types: multipliers are combined (e.g., 2.0 * 0.5 = 1.0)
    ///
    /// # Arguments
    ///
    /// * `target` - The creature being attacked
    /// * `move_` - The move being used
    pub fn attack_multiplier(&self, target: &BattleCreature, move_: &Move) -> f32 {
        let mut multiplier = 1.0;
        for defender_type in &target.species.types {
            multiplier *= type_effectiveness(&move_.move_type, defender_type);
        }
        multiplier
    }

    /// Checks if the creature has fainted (HP = 0).
    ///
    /// # Returns
    ///
    /// `true` if current_hp is 0, `false` otherwise
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::battle::BattleCreature;
    /// use rustmon::data::{Species, MoveType};
    ///
    /// let species = Species {
    ///     name: "Test".to_string(),
    ///     base_hp: 10,
    ///     base_attack: 10,
    ///     base_defense: 10,
    ///     base_speed: 10,
    ///     types: vec![MoveType::Normal],
    ///     abilities: vec![],
    ///     evolution_chain: vec![],
    /// };
    ///
    /// let mut creature = BattleCreature::new(species, vec![]);
    /// assert!(!creature.is_fainted());
    ///
    /// creature.current_hp = 0;
    /// assert!(creature.is_fainted());
    /// ```
    pub fn is_fainted(&self) -> bool {
        self.current_hp == 0
    }
}

/// Calculates type effectiveness multiplier for damage calculation.
///
/// Implements the Pokemon type chart, returning a multiplier based on
/// how effective an attacking type is against a defending type.
///
/// # Arguments
///
/// * `attack_type` - The type of the move being used
/// * `defender_type` - One of the defender's types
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
/// use rustmon::battle::type_effectiveness;
/// use rustmon::data::MoveType;
///
/// // Fire is super effective against Grass
/// assert_eq!(type_effectiveness(&MoveType::Fire, &MoveType::Grass), 2.0);
///
/// // Water is not very effective against Water
/// assert_eq!(type_effectiveness(&MoveType::Water, &MoveType::Water), 0.5);
///
/// // Electric has no effect on Ground
/// assert_eq!(type_effectiveness(&MoveType::Electric, &MoveType::Ground), 0.0);
///
/// // Normal effectiveness
/// assert_eq!(type_effectiveness(&MoveType::Normal, &MoveType::Normal), 1.0);
/// ```
///
/// # Type Chart Reference
///
/// This function implements a comprehensive type effectiveness chart
/// covering all 18 Pokemon types and their interactions. The chart
/// is based on the official Pokemon type matchups.
pub fn type_effectiveness(attack_type: &MoveType, defender_type: &MoveType) -> f32 {
    use MoveType::*;

    match (attack_type, defender_type) {
        // Super effective (2.0x)
        (Fire, Grass) | (Fire, Ice) | (Fire, Bug) | (Fire, Steel) => 2.0,
        (Water, Fire) | (Water, Ground) | (Water, Rock) => 2.0,
        (Grass, Water) | (Grass, Ground) | (Grass, Rock) => 2.0,
        (Electric, Water) | (Electric, Flying) => 2.0,
        (Ice, Grass) | (Ice, Ground) | (Ice, Flying) | (Ice, Dragon) => 2.0,
        (Fighting, Normal) | (Fighting, Ice) | (Fighting, Rock) | (Fighting, Dark) | (Fighting, Steel) => 2.0,
        (Poison, Grass) | (Poison, Fairy) => 2.0,
        (Ground, Fire) | (Ground, Electric) | (Ground, Poison) | (Ground, Rock) | (Ground, Steel) => 2.0,
        (Flying, Grass) | (Flying, Fighting) | (Flying, Bug) => 2.0,
        (Psychic, Fighting) | (Psychic, Poison) => 2.0,
        (Bug, Grass) | (Bug, Psychic) | (Bug, Dark) => 2.0,
        (Rock, Fire) | (Rock, Ice) | (Rock, Flying) | (Rock, Bug) => 2.0,
        (Ghost, Psychic) | (Ghost, Ghost) => 2.0,
        (Dragon, Dragon) => 2.0,
        (Dark, Psychic) | (Dark, Ghost) => 2.0,
        (Steel, Ice) | (Steel, Rock) | (Steel, Fairy) => 2.0,
        (Fairy, Fighting) | (Fairy, Dragon) | (Fairy, Dark) => 2.0,

        // Not very effective (0.5x)
        (Fire, Fire) | (Fire, Water) | (Fire, Rock) | (Fire, Dragon) => 0.5,
        (Water, Water) | (Water, Grass) | (Water, Dragon) => 0.5,
        (Grass, Fire) | (Grass, Grass) | (Grass, Poison) | (Grass, Flying) | (Grass, Bug) | (Grass, Dragon) | (Grass, Steel) => 0.5,
        (Electric, Electric) | (Electric, Grass) | (Electric, Dragon) => 0.5,
        (Ice, Fire) | (Ice, Water) | (Ice, Ice) | (Ice, Steel) => 0.5,
        (Fighting, Poison) | (Fighting, Flying) | (Fighting, Psychic) | (Fighting, Bug) | (Fighting, Fairy) => 0.5,
        (Poison, Poison) | (Poison, Ground) | (Poison, Rock) | (Poison, Ghost) => 0.5,
        (Ground, Grass) | (Ground, Bug) => 0.5,
        (Flying, Electric) | (Flying, Rock) | (Flying, Steel) => 0.5,
        (Psychic, Psychic) | (Psychic, Steel) => 0.5,
        (Bug, Fire) | (Bug, Fighting) | (Bug, Poison) | (Bug, Flying) | (Bug, Ghost) | (Bug, Steel) | (Bug, Fairy) => 0.5,
        (Rock, Fighting) | (Rock, Ground) | (Rock, Steel) => 0.5,
        (Ghost, Dark) => 0.5,
        (Dragon, Steel) => 0.5,
        (Dark, Fighting) | (Dark, Dark) | (Dark, Fairy) => 0.5,
        (Steel, Fire) | (Steel, Water) | (Steel, Electric) | (Steel, Steel) => 0.5,
        (Fairy, Fire) | (Fairy, Poison) | (Fairy, Steel) => 0.5,

        // No effect (0.0x)
        (Normal, Ghost) | (Fighting, Ghost) => 0.0,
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
