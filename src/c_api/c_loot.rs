#[cfg(ptr_forever_api)]
pub(super) use sim_items::c_api::c_loot::auto_loot_interaction;
pub(crate) use sim_items::c_api::c_loot::register;
pub(crate) use sim_items::c_api::c_loot::register_admin;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_items::c_api::c_loot::try_auto_loot;
