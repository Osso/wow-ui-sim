pub use sim_base::c_api::item_set_bonuses::ItemSetBonuses;
pub(crate) use sim_items::c_api::item_set_bonuses::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_items::c_api::item_set_bonuses::register_admin;
