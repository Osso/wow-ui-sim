pub(crate) use sim_frames::c_api::item_spell::cursor_slot_compatibility::auto_equip_slot;
#[cfg(not(feature = "client-wrath"))]
#[cfg(modern_retail_api)]
pub(crate) use sim_frames::c_api::item_spell::cursor_slot_compatibility::can_auto_equip_cursor_item;
#[cfg(modern_retail_api)]
pub(crate) use sim_frames::c_api::item_spell::cursor_slot_compatibility::can_cursor_go_in_slot;
pub(crate) use sim_frames::c_api::item_spell::cursor_slot_compatibility::register_classic;
#[cfg(modern_retail_api)]
pub(super) use sim_frames::c_api::item_spell::cursor_slot_compatibility::register_profession_query;
