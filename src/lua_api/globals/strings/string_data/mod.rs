//! Static string constant data for WoW UI.
//!
//! This module contains all UI string constants as static arrays,
//! separated from registration logic for maintainability.
//!
//! Split into submodules:
//! - `core_strings` - Error, game, UI, item, combat, and economy strings
//! - `more_strings` - HUD, unit frame, font, LFG, stat, and misc strings
//! - `frame_tutorials` - Tutorial flag indices of each client
//! - `game_enums` - Structured data and game error enums
//! - `game_errors` - Game error numbers of each client

pub mod core_strings;
pub mod frame_tutorials;
pub mod game_enums;
pub mod game_errors;
pub mod more_strings;

/// String constant definition: (name, value)
pub type StringDef = (&'static str, &'static str);

/// Integer constant definition: (name, value)
pub type IntDef = (&'static str, i32);

/// Float constant definition: (name, value)
pub type FloatDef = (&'static str, f64);

pub use core_strings::*;
pub use frame_tutorials::*;
pub use game_enums::*;
pub use game_errors::*;
pub use more_strings::*;
