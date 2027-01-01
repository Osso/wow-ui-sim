//! Outfit settings, catalog queries, and applied selection.
//!
//! The module is compiled for retail API epochs, WoW Forever and modern-engine
//! classic profiles whose pinned API docs declare `C_TransmogOutfitInfo`.

pub mod catalog;
pub use catalog::OutfitCatalog;
mod pending_cost_info;
pub use pending_cost_info::PendingTransmogCost;

mod viewed_slot_info;
pub use viewed_slot_info::ViewedOutfitSlotInfo;

mod model;
pub use model::OutfitState;
