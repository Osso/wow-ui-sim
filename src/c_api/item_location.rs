pub(crate) use sim_base::c_api::item_location::ItemSlot;
pub use sim_base::c_api::item_location::R88sInventoryInputs;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::item_location::read_numeric_item_slot;
pub(crate) use sim_items::c_api::item_location::register_admin;
