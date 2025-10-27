//! Rustmon - A Pokemon-like game engine in Rust
//!
//! This library provides the core game logic for a Pokemon-style battle system,
//! independent of any game engine or rendering framework.
//!
//! # Modules
//!
//! - [`data`] - Core data structures (Species, Move, MoveType)
//! - [`battle`] - Battle mechanics and damage calculation
//!
//! # Example
//!
//! ```
//! use rustmon::battle::BattleCreature;
//! use rustmon::data::{Species, Move, MoveType};
//!
//! // Create a species
//! let pikachu = Species {
//!     name: "Pikachu".to_string(),
//!     base_hp: 35,
//!     base_attack: 55,
//!     base_defense: 40,
//!     base_speed: 90,
//!     types: vec![MoveType::Electric],
//!     abilities: vec!["Static".to_string()],
//!     evolution_chain: vec!["Raichu".to_string()],
//! };
//!
//! // Create a move
//! let thunderbolt = Move {
//!     name: "Thunderbolt".to_string(),
//!     power: 90,
//!     accuracy: 1.0,
//!     move_type: MoveType::Electric,
//!     category: "Special".to_string(),
//! };
//!
//! // Create a battle creature
//! let mut attacker = BattleCreature::new(pikachu, vec![thunderbolt]);
//! ```
//!
//! # Educational Purpose
//!
//! This project demonstrates:
//! - Rust project structure (library + binary separation)
//! - Type system and enums for game logic
//! - Pattern matching for type effectiveness
//! - Integration with Bevy ECS (see `engine/main.rs`)
//!
//! # Type System
//!
//! The battle system implements the full 18-type Pokemon type chart,
//! with accurate damage multipliers for super effective (2x), not very
//! effective (0.5x), and no effect (0x) combinations.

pub mod data;
pub mod battle;
