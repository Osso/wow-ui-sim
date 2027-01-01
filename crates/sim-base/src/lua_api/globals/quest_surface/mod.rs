//! Seeded quest/runtime surface restored for the rilua global registrar.
//!
//! Master used `c_quest_api.rs` for this. The rilua branch removed that file
//! without replacing the quest/watch/objective surface, which leaves the
//! objective tracker with no watched quests to render.

pub mod data;
pub mod handlers;
pub mod legacy_globals;
