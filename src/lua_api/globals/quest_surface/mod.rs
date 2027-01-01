//! Seeded quest/runtime surface restored for the rilua global registrar.
//!
//! Master used `c_quest_api.rs` for this. The rilua branch removed that file
//! without replacing the quest/watch/objective surface, which leaves the
//! objective tracker with no watched quests to render.

pub(super) use sim_quests::lua_api::globals::quest_surface::SurfaceFn;
pub mod data;
pub(crate) mod handlers;
mod legacy_globals;
#[cfg(modern_retail_api)]
mod old_quest_queries;
mod register;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    feature = "client-wowforever"
))]
mod reward_factions;
mod task_quest;
pub use register::register_all;
