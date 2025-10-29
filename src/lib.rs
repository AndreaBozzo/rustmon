//! Rustmon - A Pokemon-like battle simulator in Rust
//!
//! This library provides a complete Pokemon-style battle system,
//! demonstrating key Rust concepts through a familiar gaming domain.
//!
//! # Architecture
//!
//! The library is organized into several modules:
//!
//! - [`types`] - The 18 Pokemon types and effectiveness calculations
//! - [`moves`] - Move definitions and categories
//! - [`traits`] - The Battler trait for polymorphic battle behavior
//! - [`pokemon`] - Pokemon data structures and implementations
//! - [`battle`] - Battle simulation functions using generic programming
//!
//! # Key Rust Concepts Demonstrated
//!
//! ## Ownership and Borrowing
//!
//! The battle system demonstrates Rust's ownership patterns:
//!
//! ```
//! use rustmon::pokemon::Pokemon;
//! use rustmon::types::PokemonType;
//! use rustmon::moves::{Move, MoveCategory};
//! use rustmon::battle::simulate_attack;
//!
//! let attacker = Pokemon::new(
//!     "Charmander".to_string(),
//!     39, 52, 43, 65,
//!     vec![PokemonType::Fire],
//! );
//!
//! let mut defender = Pokemon::new(
//!     "Bulbasaur".to_string(),
//!     45, 49, 49, 45,
//!     vec![PokemonType::Grass],
//! );
//!
//! let ember = Move {
//!     name: "Ember".to_string(),
//!     power: 40,
//!     accuracy: 1.0,
//!     move_type: PokemonType::Fire,
//!     category: MoveCategory::Special,
//! };
//!
//! // Immutable borrow of attacker, mutable borrow of defender
//! simulate_attack(&attacker, &mut defender, &ember);
//! ```
//!
//! ## Enums and Pattern Matching
//!
//! Type effectiveness uses exhaustive pattern matching:
//!
//! ```
//! use rustmon::types::PokemonType;
//!
//! let fire = PokemonType::Fire;
//! let grass = PokemonType::Grass;
//!
//! // Pattern matching ensures all cases are handled
//! let effectiveness = fire.effectiveness_against(grass);
//! assert_eq!(effectiveness, 2.0); // Super effective!
//! ```
//!
//! ## Traits and Generic Programming
//!
//! The Battler trait enables polymorphic battle functions:
//!
//! ```
//! use rustmon::traits::Battler;
//!
//! fn print_hp<B: Battler>(battler: &B) {
//!     println!("{} has {} HP", battler.name(), battler.current_hp());
//! }
//! ```
//!
//! # Educational Purpose
//!
//! This project demonstrates:
//! - Rust project structure (library with modules)
//! - Type system and enums for game logic
//! - Pattern matching for type effectiveness
//! - Traits for shared behavior
//! - Generic functions with trait bounds
//! - Ownership patterns (immutable/mutable borrowing)
//! - Documentation with examples

pub mod types;
pub mod moves;
pub mod traits;
pub mod pokemon;
pub mod battle;

// Re-export commonly used types for convenience
pub use types::PokemonType;
pub use moves::{Move, MoveCategory};
pub use traits::Battler;
pub use pokemon::Pokemon;
pub use battle::{simulate_attack, simulate_battle, print_stats, TurnResult, BattleResult};
