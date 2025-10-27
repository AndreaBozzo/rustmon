//! Bevy ECS game engine implementation for Rustmon.
//!
//! This binary demonstrates how to integrate Bevy's Entity Component System
//! with the core battle logic. It runs a headless simulation (no GUI) of a
//! battle between Charmander and Bulbasaur.
//!
//! # Architecture
//!
//! This uses Bevy's ECS pattern:
//! - **Entities**: Player creature and Enemy creature
//! - **Components**: BattleCreature, Player/Enemy markers
//! - **Resources**: AttackTimer for turn-based combat
//! - **Systems**: spawn_creatures, simulate_attack, check_battle_end

use bevy::prelude::*;
use rustmon::battle::BattleCreature as CoreBattleCreature;
use rustmon::data::{Move, Species, MoveType};

/// Entry point for the Bevy application.
///
/// Sets up a minimal Bevy app without rendering (headless mode)
/// and runs the battle simulation.
fn main() {
    App::new()
        .add_plugins(MinimalPlugins)  // Solo i plugin essenziali, senza rendering
        .add_systems(Startup, spawn_creatures)
        .add_systems(Update, (simulate_attack, check_battle_end))
        .run();
}

/// Bevy Component wrapper around the core BattleCreature.
///
/// This newtype pattern allows us to use BattleCreature as a Bevy Component
/// while keeping the core battle logic independent of Bevy.
#[derive(Component, Clone, Debug)]
struct BattleCreature(CoreBattleCreature);

/// Marker component for the player's creature.
#[derive(Component)]
struct Player;

/// Marker component for the enemy creature.
#[derive(Component)]
struct Enemy;

/// Timer resource for turn-based combat.
///
/// Controls how often attacks occur (every 2 seconds).
#[derive(Resource)]
struct AttackTimer(Timer);

/// Bevy startup system that spawns the battle participants.
///
/// Creates two entities:
/// - Player's Charmander (Fire type) with Ember
/// - Enemy's Bulbasaur (Grass type) with Vine Whip
///
/// Also initializes the AttackTimer resource for turn-based combat.
///
/// # Bevy System
///
/// This is a Bevy system function that runs once at startup.
/// It uses `Commands` to spawn entities and insert resources.
fn spawn_creatures(mut commands: Commands) {
    // Create Charmander (player)
    let charmander = Species {
        name: "Charmander".to_string(),
        base_hp: 39,
        base_attack: 52,
        base_defense: 43,
        base_speed: 65,
        types: vec![MoveType::Fire],
        abilities: vec!["Blaze".to_string()],
        evolution_chain: vec!["Charmeleon".to_string(), "Charizard".to_string()],
    };

    let ember = Move {
        name: "Ember".to_string(),
        power: 40,
        accuracy: 1.0,
        move_type: MoveType::Fire,
        category: "Special".to_string(),
    };

    let player_creature = BattleCreature(CoreBattleCreature::new(charmander, vec![ember.clone()]));

    commands.spawn((player_creature, Player));

    // Create Bulbasaur (enemy)
    let bulbasaur = Species {
        name: "Bulbasaur".to_string(),
        base_hp: 45,
        base_attack: 49,
        base_defense: 49,
        base_speed: 45,
        types: vec![MoveType::Grass],
        abilities: vec!["Overgrow".to_string()],
        evolution_chain: vec!["Ivysaur".to_string(), "Venusaur".to_string()],
    };

    let vine_whip = Move {
        name: "Vine Whip".to_string(),
        power: 45,
        accuracy: 1.0,
        move_type: MoveType::Grass,
        category: "Physical".to_string(),
    };

    let enemy_creature = BattleCreature(CoreBattleCreature::new(bulbasaur, vec![vine_whip]));

    commands.spawn((enemy_creature, Enemy));

    // Setup attack timer (attack every 2 seconds)
    commands.insert_resource(AttackTimer(Timer::from_seconds(2.0, TimerMode::Repeating)));
}

/// Bevy update system that simulates turn-based combat.
///
/// Every 2 seconds (controlled by AttackTimer), the player's creature
/// attacks the enemy. Damage is calculated based on move power and
/// type effectiveness, then printed to console.
///
/// # Bevy System
///
/// This system runs every frame and:
/// 1. Ticks the attack timer
/// 2. When timer finishes, performs an attack
/// 3. Prints battle log to console
/// 4. Checks if enemy has fainted
///
/// # Queries
///
/// Uses Bevy queries with marker components to distinguish player from enemy.
/// The `Without` filter prevents querying the same entity twice.
fn simulate_attack(
    time: Res<Time>,
    mut timer: ResMut<AttackTimer>,
    mut query_player: Query<&mut BattleCreature, (With<Player>, Without<Enemy>)>,
    mut query_enemy: Query<&mut BattleCreature, (With<Enemy>, Without<Player>)>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        if let (Ok(mut player), Ok(mut enemy)) = (query_player.get_single_mut(), query_enemy.get_single_mut()) {
            if !player.0.is_fainted() && !enemy.0.is_fainted() {
                let player_move = player.0.moves[0].clone();

                println!("{} uses {}!", player.0.species.name, player_move.name);
                let multiplier = player.0.attack_multiplier(&enemy.0, &player_move);
                player.0.attack(&mut enemy.0, &player_move);

                println!("  Deals {} damage to {} ({}x effectiveness)",
                    player_move.power as f32 * multiplier,
                    enemy.0.species.name,
                    multiplier
                );
                println!("  {} HP: {}/{}", enemy.0.species.name, enemy.0.current_hp, enemy.0.species.base_hp);

                if enemy.0.is_fainted() {
                    println!("\n{} fainted!", enemy.0.species.name);
                    println!("{} wins the battle!", player.0.species.name);
                }
            }
        }
    }
}

/// Bevy update system that checks if the battle has ended.
///
/// When the enemy creature faints (HP = 0), this system sends
/// an AppExit event to gracefully shut down the application.
///
/// # Bevy System
///
/// This runs every frame and exits the app when the battle is over.
/// Uses EventWriter to send Bevy's built-in exit event.
fn check_battle_end(
    query_enemy: Query<&BattleCreature, With<Enemy>>,
    mut exit: EventWriter<bevy::app::AppExit>,
) {
    if let Ok(enemy) = query_enemy.get_single() {
        if enemy.0.is_fainted() {
            exit.send(bevy::app::AppExit);
        }
    }
}
