#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::item_spell::item_equip::settle::dual_wield;
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(crate) use sim_base::c_api::item_spell::item_equip::settle::dual_wield;
pub(crate) use sim_base::c_api::item_spell::item_equip::settle::takes_both_hands;
