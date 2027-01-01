pub use sim_base::c_api::weapon_enchants::TEMPORARY_ENCHANT_TYPE;
pub use sim_base::c_api::weapon_enchants::WeaponEnchant;
pub(super) use sim_items::c_api::weapon_enchants::register;
#[cfg(feature = "temporary-enchant-cancel")]
pub(super) use sim_items::c_api::weapon_enchants::remove_temporary;
