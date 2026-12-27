//! MoBe Keel: the rules (src/engine.rs) and the simulated players (src/players.rs).
//!
//! Nothing in here draws anything; the window is src/main.rs and the files beside it.

pub mod engine;
pub mod players;

/// The game's version, from Cargo.toml. (The Android app's own is always 0.0.0.)
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
