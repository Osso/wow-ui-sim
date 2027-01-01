//! Simulator-only admin helpers for starting and ending player interactions.
//!
//! These belong under `A_Admin` because they drive test/simulator state. They
//! must not leak as WoW globals.

use crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE;

pub fn player_interaction_type(name: &str) -> i32 {
    PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|entry| *entry == name)
        .expect("PlayerInteractionType enum entry must exist") as i32
}
