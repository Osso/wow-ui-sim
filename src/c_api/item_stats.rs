pub use sim_base::c_api::item_stats::ItemStatsState;
pub(crate) use sim_items::c_api::item_stats::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_items::c_api::item_stats::register_admin;
