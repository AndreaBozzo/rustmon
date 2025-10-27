# Rustmon

A Pokemon-like game written in Rust using the Bevy game engine.

**Educational Project**: This is a learning project for Rust programming and game development, created for educational purposes. It may serve as an example for the Rust Italian community and features extensive doc strings([rust-ita on GitHub](https://github.com/rust-ita)).

**Disclaimer**: Pokemon is a trademark of Nintendo/Game Freak/The Pokemon Company. This project is not affiliated with, endorsed by, or associated with Nintendo. This is a fan project for educational purposes only.

## Project Structure

```
rustmon/
├── core/          # Game logic and data models
│   ├── data.rs    # Species, Move, and MoveType definitions
│   └── battle.rs  # Battle system and damage calculation
└── engine/        # Rendering and game loop (Bevy)
    └── main.rs    # ECS setup and game systems
```

## Features

- Complete Pokemon type system (18 types)
- Type effectiveness and damage calculation
- ECS architecture with Bevy
- Headless battle simulation (no GUI for now)
- Battle example: Charmander vs Bulbasaur

## Build & Run

```bash
cargo build
cargo run
```

First build takes a few minutes to download and compile Bevy.

## Educational Goals

This project demonstrates:
- Rust project structure with library and binary separation
- Bevy ECS (Entity Component System) architecture
- Game logic implementation in Rust
- Type system and pattern matching
- Headless game simulation

## License

MIT License - See [LICENSE](LICENSE) file for details.

This project is not affiliated with, endorsed by, or associated with Nintendo, Game Freak, or The Pokemon Company.
