//! Battle system with generic functions and ownership patterns.
//!
//! This module demonstrates Rust's ownership system through battle mechanics:
//! - Immutable borrowing (&T) for reading attacker stats
//! - Mutable borrowing (&mut T) for modifying defender HP
//! - Generic functions with trait bounds for polymorphism

use crate::moves::Move;
use crate::traits::Battler;

/// Result of a single battle turn.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnResult {
    /// Attack succeeded and dealt damage
    Hit { damage: u32, effectiveness: f32 },
    /// Attack missed
    Miss,
    /// Target has fainted
    Faint,
}

/// Result of a complete battle.
#[derive(Debug, Clone, PartialEq)]
pub enum BattleResult {
    /// First battler won
    Winner1,
    /// Second battler won
    Winner2,
    /// Battle is still ongoing
    Ongoing,
}

/// Simulates a single attack from attacker to defender.
///
/// This function demonstrates Rust's ownership patterns:
/// - `attacker`: immutable borrow (&T) - we only read stats
/// - `defender`: mutable borrow (&mut D) - we modify HP
/// - `move_used`: immutable borrow (&Move) - we only read move data
///
/// # Generic Parameters
///
/// * `A: Battler` - The attacker type (must implement Battler)
/// * `D: Battler` - The defender type (must implement Battler)
///
/// # Arguments
///
/// * `attacker` - The Pokemon performing the attack (immutable reference)
/// * `defender` - The Pokemon receiving the attack (mutable reference)
/// * `move_used` - The move being used (immutable reference)
///
/// # Returns
///
/// A `TurnResult` indicating what happened during the turn.
///
/// # Examples
///
/// ```
/// use rustmon::pokemon::Pokemon;
/// use rustmon::types::PokemonType;
/// use rustmon::moves::{Move, MoveCategory};
/// use rustmon::battle::{simulate_attack, TurnResult};
/// use rustmon::traits::Battler;
///
/// let charmander = Pokemon::new(
///     "Charmander".to_string(),
///     39, 52, 43, 65,
///     vec![PokemonType::Fire],
/// );
///
/// let mut bulbasaur = Pokemon::new(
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
/// // Immutable borrow of attacker, mutable borrow of defender
/// let result = simulate_attack(&charmander, &mut bulbasaur, &ember);
///
/// match result {
///     TurnResult::Hit { damage, effectiveness } => {
///         println!("Hit for {} damage! ({}x effective)", damage, effectiveness);
///     }
///     TurnResult::Faint => println!("Target fainted!"),
///     TurnResult::Miss => println!("Attack missed!"),
/// }
/// ```
pub fn simulate_attack<A: Battler, D: Battler>(
    attacker: &A,
    defender: &mut D,
    move_used: &Move,
) -> TurnResult {
    // Check accuracy (simplified - random chance in full implementation)
    if move_used.accuracy < 1.0 {
        // For now, always hit if accuracy is not 1.0
        // In full implementation, use random number generator
    }

    // Calculate damage using trait method
    let damage = attacker.calculate_damage(defender, move_used);

    // Calculate effectiveness for feedback
    let mut effectiveness = 1.0;
    for defender_type in defender.types() {
        effectiveness *= move_used.move_type.effectiveness_against(defender_type);
    }

    // Apply damage to defender (mutable borrow allows modification)
    defender.take_damage(damage);

    // Check if defender fainted
    if !defender.can_battle() {
        TurnResult::Faint
    } else {
        TurnResult::Hit {
            damage,
            effectiveness,
        }
    }
}

/// Simulates a complete turn-based battle between two battlers.
///
/// This function demonstrates multiple ownership patterns:
/// - Both battlers need mutable borrows since either can take damage
/// - Moves are borrowed immutably
///
/// The battle continues until one battler faints.
///
/// # Generic Parameters
///
/// * `B1: Battler` - First battler type
/// * `B2: Battler` - Second battler type
///
/// # Arguments
///
/// * `battler1` - First Pokemon (mutable reference)
/// * `move1` - Move used by first Pokemon (immutable reference)
/// * `battler2` - Second Pokemon (mutable reference)
/// * `move2` - Move used by second Pokemon (immutable reference)
///
/// # Returns
///
/// A `BattleResult` indicating the winner.
///
/// # Examples
///
/// ```
/// use rustmon::pokemon::Pokemon;
/// use rustmon::types::PokemonType;
/// use rustmon::moves::{Move, MoveCategory};
/// use rustmon::battle::{simulate_battle, BattleResult};
///
/// let mut charmander = Pokemon::new(
///     "Charmander".to_string(),
///     39, 52, 43, 65,
///     vec![PokemonType::Fire],
/// );
///
/// let mut bulbasaur = Pokemon::new(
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
/// let vine_whip = Move {
///     name: "Vine Whip".to_string(),
///     power: 45,
///     accuracy: 1.0,
///     move_type: PokemonType::Grass,
///     category: MoveCategory::Physical,
/// };
///
/// // Both need mutable borrows for the battle
/// let result = simulate_battle(
///     &mut charmander,
///     &ember,
///     &mut bulbasaur,
///     &vine_whip,
/// );
///
/// match result {
///     BattleResult::Winner1 => println!("{} wins!", charmander.name()),
///     BattleResult::Winner2 => println!("{} wins!", bulbasaur.name()),
///     BattleResult::Ongoing => println!("Battle continues..."),
/// }
/// ```
pub fn simulate_battle<B1: Battler, B2: Battler>(
    battler1: &mut B1,
    move1: &Move,
    battler2: &mut B2,
    move2: &Move,
) -> BattleResult {
    // Simple turn-based battle loop
    // In full implementation, consider speed stats for turn order

    loop {
        // Battler 1's turn
        if battler1.can_battle() {
            let result = simulate_attack(battler1, battler2, move1);
            if result == TurnResult::Faint {
                return BattleResult::Winner1;
            }
        }

        // Battler 2's turn
        if battler2.can_battle() {
            let result = simulate_attack(battler2, battler1, move2);
            if result == TurnResult::Faint {
                return BattleResult::Winner2;
            }
        }

        // Safety check to prevent infinite loop
        if !battler1.can_battle() && !battler2.can_battle() {
            return BattleResult::Ongoing;
        }
    }
}

/// Prints battle statistics for a battler.
///
/// This function demonstrates immutable borrowing - we only need to
/// read the battler's state, not modify it.
///
/// # Generic Parameters
///
/// * `B: Battler` - Any type that implements Battler
///
/// # Arguments
///
/// * `battler` - The battler to print stats for (immutable reference)
///
/// # Examples
///
/// ```
/// use rustmon::pokemon::Pokemon;
/// use rustmon::types::PokemonType;
/// use rustmon::battle::print_stats;
///
/// let pikachu = Pokemon::new(
///     "Pikachu".to_string(),
///     35, 55, 40, 90,
///     vec![PokemonType::Electric],
/// );
///
/// print_stats(&pikachu);
/// // Output: Pikachu: 35/35 HP | ATK: 55 | DEF: 40
/// ```
pub fn print_stats<B: Battler>(battler: &B) {
    println!(
        "{}: {}/{} HP | ATK: {} | DEF: {}",
        battler.name(),
        battler.current_hp(),
        battler.max_hp(),
        battler.attack_stat(),
        battler.defense_stat()
    );
}
