//! Outfit settings, catalog queries, and applied selection.
//!
//! The module is compiled for retail API epochs, WoW Forever and modern-engine
//! classic profiles whose pinned API docs declare `C_TransmogOutfitInfo`.

pub(super) use sim_housing::c_api::c_transmog_outfit_info::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_housing::c_api::c_transmog_outfit_info::register_admin;
mod catalog;
pub use catalog::{OutfitCatalog, OutfitEntry};

mod actions;
#[cfg(feature = "retail-12-0-5")]
#[cfg(not(feature = "client-wrath"))]
pub(crate) use actions::run_outfit_command;
mod pending_cost_info;
pub use pending_cost_info::PendingTransmogCost;

mod viewed_slot_info;
pub use viewed_slot_info::ViewedOutfitSlotInfo;

mod model;
pub use model::{OutfitContents, OutfitState, SituationCategory, SituationGroup};
mod sheathe;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sheathe::register_admin as register_sheathe_admin;
