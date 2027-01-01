//! Item rows of the active client. Its table decides which items exist and gives their values;
//! the detailed rows add only the fields that the table lacks.
//! See `docs/specs/client-item-tables.md`.

pub(crate) use sim_base::items::item_kind;
pub use sim_data::items::ItemInfo;
