//! Simple battle example demonstrating ownership patterns
//!
//! This example shows:
//! - Creating Pokemon with different types
//! - Teaching them moves
//! - Simulating a turn-based battle
//! - Ownership patterns (immutable and mutable borrows)

use rustmon::{Pokemon, PokemonType, Move, MoveCategory, Battler};
use rustmon::battle::{simulate_attack, print_stats, TurnResult};

fn main() {
    println!("=== Rustmon Battle Simulator ===\n");

    // Create two Pokemon with their base stats
    // Ownership: These variables own their Pokemon
    let mut charmander = Pokemon::new(
        "Charmander".to_string(),
        39,  // HP
        52,  // Attack
        43,  // Defense
        65,  // Speed
        vec![PokemonType::Fire],
    );

    let mut bulbasaur = Pokemon::new(
        "Bulbasaur".to_string(),
        45,  // HP
        49,  // Attack
        49,  // Defense
        45,  // Speed
        vec![PokemonType::Grass],
    );

    // Create moves
    // Ownership: These variables own their Move structs
    let ember = Move {
        name: "Ember".to_string(),
        power: 40,
        accuracy: 1.0,
        move_type: PokemonType::Fire,
        category: MoveCategory::Special,
    };

    let vine_whip = Move {
        name: "Vine Whip".to_string(),
        power: 45,
        accuracy: 1.0,
        move_type: PokemonType::Grass,
        category: MoveCategory::Physical,
    };

    // Teach moves to Pokemon
    // Mutable borrow: learn_move needs &mut self
    charmander.learn_move(ember.clone());
    bulbasaur.learn_move(vine_whip.clone());

    // Print initial stats
    // Immutable borrow: print_stats only reads data
    println!("Initial stats:");
    print_stats(&charmander);
    print_stats(&bulbasaur);
    println!();

    // Simulate a single attack
    // Ownership pattern: immutable borrow of attacker, mutable borrow of defender
    println!("{} uses {}!", charmander.name(), ember.name);
    let result = simulate_attack(&charmander, &mut bulbasaur, &ember);

    match result {
        TurnResult::Hit { damage, effectiveness } => {
            println!(
                "Hit for {} damage! ({}x effectiveness)",
                damage, effectiveness
            );
        }
        TurnResult::Faint => {
            println!("{} fainted!", bulbasaur.name());
        }
        TurnResult::Miss => {
            println!("Attack missed!");
        }
    }

    println!();
    print_stats(&bulbasaur);
    println!();

    // Demonstrate type effectiveness
    println!("=== Type Effectiveness Demo ===\n");

    let fire = PokemonType::Fire;
    let water = PokemonType::Water;
    let grass = PokemonType::Grass;
    let electric = PokemonType::Electric;
    let ground = PokemonType::Ground;

    println!(
        "Fire vs Grass: {}x (super effective)",
        fire.effectiveness_against(grass)
    );
    println!(
        "Fire vs Water: {}x (not very effective)",
        fire.effectiveness_against(water)
    );
    println!(
        "Water vs Grass: {}x (not very effective)",
        water.effectiveness_against(grass)
    );
    println!(
        "Electric vs Ground: {}x (no effect)",
        electric.effectiveness_against(ground)
    );

    println!("\n=== Battle Complete ===");
}
