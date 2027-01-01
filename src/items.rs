//! Item rows of the active client. Its table decides which items exist and gives their values;
//! the detailed rows add only the fields that the table lacks.
//! See `docs/specs/client-item-tables.md`.

pub use sim_base::items::ItemOverrides;
pub use sim_base::items::get_item;
pub use sim_data::items::{ITEM_DB, ItemInfo};
pub(crate) use sim_items::items::item_set;
