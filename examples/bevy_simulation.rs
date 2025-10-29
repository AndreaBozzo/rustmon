//! Bevy ECS integration example for Rustmon.
//!
//! This example demonstrates how to integrate Bevy's Entity Component System
//! with the Rustmon battle system. It runs a headless simulation (no GUI) of a
//! battle between Charmander and Bulbasaur.
//!
//! # Architecture
//!
//! This uses Bevy's ECS pattern:
//! - **Entities**: Player Pokemon and Enemy Pokemon
//! - **Components**: Pokemon wrapped as Bevy components, Player/Enemy markers
//! - **Resources**: AttackTimer for turn-based combat
//! - **Systems**: spawn_pokemon, simulate_turn, check_battle_end
//!
//! # Running This Example
//!
//! ```bash
//! cargo run --example bevy_simulation
//! ```

use bevy::prelude::*;
use rustmon::{Pokemon, PokemonType, Move, MoveCategory, Battler};

fn main() {
    println!("=== Bevy ECS Battle Simulation ===\n");

    App::new()
        .add_plugins(MinimalPlugins)  // Headless mode - no rendering
        .add_systems(Startup, spawn_pokemon)
        .add_systems(Update, (simulate_turn, check_battle_end))
        .run();
}

/// Bevy Component wrapper for Pokemon.
#[derive(Component)]
struct BattlePokemon(Pokemon);

/// Marker component for the player's Pokemon.
#[derive(Component)]
struct Player;

/// Marker component for the enemy Pokemon.
#[derive(Component)]
struct Enemy;

/// Timer resource for turn-based combat (attacks every 2 seconds).
#[derive(Resource)]
struct AttackTimer(Timer);

/// Bevy startup system that spawns the battle participants.
fn spawn_pokemon(mut commands: Commands) {
    // Create Charmander (player)
    let mut charmander = Pokemon::new(
        "Charmander".to_string(),
        39,  // HP
        52,  // Attack
        43,  // Defense
        65,  // Speed
        vec![PokemonType::Fire],
    );

    let ember = Move {
        name: "Ember".to_string(),
        power: 40,
        accuracy: 1.0,
        move_type: PokemonType::Fire,
        category: MoveCategory::Special,
    };

    charmander.learn_move(ember);

    commands.spawn((BattlePokemon(charmander), Player));

    // Create Bulbasaur (enemy)
    let mut bulbasaur = Pokemon::new(
        "Bulbasaur".to_string(),
        45,  // HP
        49,  // Attack
        49,  // Defense
        45,  // Speed
        vec![PokemonType::Grass],
    );

    let vine_whip = Move {
        name: "Vine Whip".to_string(),
        power: 45,
        accuracy: 1.0,
        move_type: PokemonType::Grass,
        category: MoveCategory::Physical,
    };

    bulbasaur.learn_move(vine_whip);

    commands.spawn((BattlePokemon(bulbasaur), Enemy));

    // Setup attack timer (attack every 2 seconds)
    commands.insert_resource(AttackTimer(Timer::from_seconds(2.0, TimerMode::Repeating)));

    println!("Battle begins!\n");
}

/// Bevy update system that simulates turn-based combat.
///
/// Every 2 seconds, the player's Pokemon attacks the enemy.
/// Uses the Battler trait methods for damage calculation.
fn simulate_turn(
    time: Res<Time>,
    mut timer: ResMut<AttackTimer>,
    mut query_player: Query<&mut BattlePokemon, (With<Player>, Without<Enemy>)>,
    mut query_enemy: Query<&mut BattlePokemon, (With<Enemy>, Without<Player>)>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        if let (Ok(mut player_wrapper), Ok(mut enemy_wrapper)) =
            (query_player.get_single_mut(), query_enemy.get_single_mut())
        {
            let player = &mut player_wrapper.0;
            let enemy = &mut enemy_wrapper.0;

            // Only continue if both can battle
            if player.can_battle() && enemy.can_battle() {
                let player_move = player.moves[0].clone();

                println!("{} uses {}!", player.name(), player_move.name);

                // Calculate damage using trait method
                let damage = player.calculate_damage(enemy, &player_move);

                // Calculate effectiveness for display
                let mut effectiveness = 1.0;
                for enemy_type in enemy.types() {
                    effectiveness *= player_move.move_type.effectiveness_against(enemy_type);
                }

                // Apply damage
                enemy.take_damage(damage);

                println!(
                    "  Deals {} damage ({}x effectiveness)",
                    damage, effectiveness
                );
                println!("  {} HP: {}/{}\n", enemy.name(), enemy.current_hp(), enemy.max_hp());

                if !enemy.can_battle() {
                    println!("{} fainted!", enemy.name());
                    println!("{} wins the battle!\n", player.name());
                }
            }
        }
    }
}

/// Bevy update system that checks if the battle has ended.
///
/// When the enemy Pokemon faints, this system sends an AppExit event.
fn check_battle_end(
    query_enemy: Query<&BattlePokemon, With<Enemy>>,
    mut exit: EventWriter<bevy::app::AppExit>,
) {
    if let Ok(enemy_wrapper) = query_enemy.get_single() {
        if !enemy_wrapper.0.can_battle() {
            exit.send(bevy::app::AppExit::Success);
        }
    }
}
