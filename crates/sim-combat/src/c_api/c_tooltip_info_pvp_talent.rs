#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_tooltip_info_pvp_talent::PvpTalentSlotInput;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::c_tooltip_info_pvp_talent::slot_unlock_level;
