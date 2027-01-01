//! `C_LootHistory` of Mists, Era and Anniversary: the rolls of the group, newest first.
//! VERIFIED on Mists (answer 345, part 4); INFERRED on Era and Anniversary.
//! Contract: docs/specs/classic-loot-history.md.

pub(crate) use sim_items::c_api::classic_loot_history::register;
mod events;

pub(crate) use events::{publish_choice, publish_completion, publish_start, release_waiting};
