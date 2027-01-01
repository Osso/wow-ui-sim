//! Learned and previewed talents of the Vanilla, TBC and Wrath talent trees.
//!
//! See `docs/specs/classic-talents.md`.

pub use sim_base::c_api::classic_talents::ClassicTalentState;
pub use sim_base::c_api::classic_talents::Ranks;
pub use sim_combat::c_api::classic_talents::active_group;
pub use sim_combat::c_api::classic_talents::add_preview;
pub use sim_combat::c_api::classic_talents::class_id;
pub use sim_combat::c_api::classic_talents::group_count;
pub use sim_combat::c_api::classic_talents::learn;
pub use sim_combat::c_api::classic_talents::learn_preview;
pub use sim_combat::c_api::classic_talents::reset_preview;
pub use sim_combat::c_api::classic_talents::rows;
pub use sim_combat::c_api::classic_talents::tooltip_talent_id;
pub use sim_combat::c_api::classic_talents::unlearn_all;
pub use sim_combat::c_api::classic_talents::unspent_points;
pub mod catalog;
mod tooltip;

pub(crate) use tooltip::tooltip_lines;
