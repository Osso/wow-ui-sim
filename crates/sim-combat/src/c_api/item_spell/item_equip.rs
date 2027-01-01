pub(crate) use sim_base::c_api::item_spell::item_equip::find_identity_slot;
pub(crate) use sim_base::c_api::item_spell::item_equip::owned_tooltip_guid;
pub(crate) use sim_base::c_api::item_spell::item_equip::parse_owned_tooltip_guid;
pub mod settle;
pub(crate) use settle::{dual_wield, takes_both_hands};
