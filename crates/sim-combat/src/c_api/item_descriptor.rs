pub use sim_base::c_api::item_descriptor::ItemDescriptor;
pub mod link;
pub mod scaling;

pub(crate) use scaling::spell_level_range;

pub(crate) use link::parse_bounded_item_link;
