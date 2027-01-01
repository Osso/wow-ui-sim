pub(crate) use sim_items::lua_api::globals::inventory_slot::get_inventory_slot_info;
pub(crate) use sim_items::lua_api::globals::inventory_slot::lookup_numeric_slot;
pub(crate) use sim_items::lua_api::globals::inventory_slot::lookup_slot;
#[cfg(not(feature = "retail-12-1-0"))]
pub use sim_items::lua_api::globals::inventory_slot::register_all;
