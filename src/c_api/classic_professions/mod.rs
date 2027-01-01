//! Professions of the Vanilla, TBC and Wrath trade skill and craft windows.
//!
//! See `docs/specs/classic-professions.md`.

pub use sim_base::c_api::classic_professions::ClassicProfessionState;
pub use sim_base::c_api::classic_professions::ENCHANTING;
pub use sim_base::c_api::classic_professions::EntryMask;
pub use sim_base::c_api::classic_professions::Making;
pub use sim_base::c_api::classic_professions::Window;
pub use sim_base::c_api::classic_professions::item_count;
pub use sim_items::c_api::classic_professions::BLACKSMITHING;
pub use sim_items::c_api::classic_professions::Crafted;
pub use sim_items::c_api::classic_professions::available;
pub use sim_items::c_api::classic_professions::craft;
pub use sim_items::c_api::classic_professions::difficulty;
pub use sim_items::c_api::classic_professions::has_room;
pub use sim_items::c_api::classic_professions::items_made;
pub use sim_items::c_api::classic_professions::max_rank;
pub use sim_items::c_api::classic_professions::missing_tool;
pub use sim_items::c_api::classic_professions::rank;
pub mod list;
pub mod trainer;
pub use crate::c_api::profession_catalog as catalog;
