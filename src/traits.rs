//! Trait definitions for battle system.
//!
//! This module defines the core traits that enable polymorphic behavior
//! in the battle system, allowing different types to participate in battles.

use crate::moves::Move;
use crate::types::PokemonType;

/// A trait for entities that can participate in battles.
///
/// This trait defines the essential methods needed for combat mechanics,
/// including querying stats, managing HP, and calculating damage.
///
/// # Required Methods
///
/// Implementors must provide:
/// - Identity: `name()`
/// - Health: `current_hp()`, `max_hp()`
/// - Stats: `attack_stat()`, `defense_stat()`
/// - Type: `battle_type()`
/// - Damage application: `take_damage()`
///
/// # Default Methods
///
/// The trait provides default implementations for:
/// - `can_battle()` - Checks if HP > 0
/// - `calculate_damage()` - Computes damage using stats and type effectiveness
///
/// # Examples
///
/// ```
/// use rustmon::traits::Battler;
/// use rustmon::types::PokemonType;
/// use rustmon::moves::Move;
///
/// fn print_battle_status<T: Battler>(battler: &T) {
///     println!("{}: {}/{} HP",
///         battler.name(),
///         battler.current_hp(),
///         battler.max_hp()
///     );
/// }
/// ```
pub trait Battler {
    /// Returns the name of this battler.
    fn name(&self) -> &str;

    /// Returns the current HP of this battler.
    fn current_hp(&self) -> u32;

    /// Returns the maximum HP of this battler.
    fn max_hp(&self) -> u32;

    /// Returns the attack stat of this battler.
    fn attack_stat(&self) -> u32;

    /// Returns the defense stat of this battler.
    fn defense_stat(&self) -> u32;

    /// Returns the primary type of this battler.
    ///
    /// For dual-type Pokemon, this should return the first type.
    /// For full type effectiveness, use the `types()` method if available.
    fn battle_type(&self) -> PokemonType;

    /// Returns all types of this battler.
    ///
    /// Default implementation returns a single-element vector with the battle_type.
    /// Dual-type Pokemon should override this to return both types.
    fn types(&self) -> Vec<PokemonType> {
        vec![self.battle_type()]
    }

    /// Applies damage to this battler, reducing current HP.
    ///
    /// # Arguments
    ///
    /// * `damage` - The amount of damage to apply
    fn take_damage(&mut self, damage: u32);

    /// Checks if this battler can still fight.
    ///
    /// Default implementation returns `true` if current HP > 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::pokemon::Pokemon;
    /// use rustmon::traits::Battler;
    /// use rustmon::types::PokemonType;
    ///
    /// let mut pikachu = Pokemon::new(
    ///     "Pikachu".to_string(),
    ///     35, 55, 40, 90,
    ///     vec![PokemonType::Electric],
    /// );
    ///
    /// assert!(pikachu.can_battle());
    ///
    /// pikachu.take_damage(35);
    /// assert!(!pikachu.can_battle());
    /// ```
    fn can_battle(&self) -> bool {
        self.current_hp() > 0
    }

    /// Calculates damage dealt to a defender using a move.
    ///
    /// This method implements the damage calculation formula considering:
    /// - Move power
    /// - Attacker's attack stat
    /// - Defender's defense stat
    /// - Type effectiveness (for all of defender's types)
    ///
    /// # Arguments
    ///
    /// * `defender` - The battler receiving the attack (immutable reference)
    /// * `move_used` - The move being used (immutable reference)
    ///
    /// # Returns
    ///
    /// The calculated damage as a `u32`. Returns 0 if the move has 0 power.
    ///
    /// # Examples
    ///
    /// ```
    /// use rustmon::pokemon::Pokemon;
    /// use rustmon::traits::Battler;
    /// use rustmon::types::PokemonType;
    /// use rustmon::moves::{Move, MoveCategory};
    ///
    /// let charmander = Pokemon::new(
    ///     "Charmander".to_string(),
    ///     39, 52, 43, 65,
    ///     vec![PokemonType::Fire],
    /// );
    ///
    /// let bulbasaur = Pokemon::new(
    ///     "Bulbasaur".to_string(),
    ///     45, 49, 49, 45,
    ///     vec![PokemonType::Grass],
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
    /// let damage = charmander.calculate_damage(&bulbasaur, &ember);
    /// // Fire is super effective against Grass, so damage should be significant
    /// assert!(damage > 0);
    /// ```
    fn calculate_damage<D: Battler>(&self, defender: &D, move_used: &Move) -> u32 {
        if move_used.power == 0 {
            return 0;
        }

        // Calculate type effectiveness multiplier for all defender types
        let mut multiplier = 1.0;
        for defender_type in defender.types() {
            multiplier *= move_used.move_type.effectiveness_against(defender_type);
        }

        // Simplified damage formula
        let base_damage = (move_used.power * self.attack_stat()) / defender.defense_stat();
        let final_damage = (base_damage as f32 * multiplier) as u32;

        final_damage
    }
}
