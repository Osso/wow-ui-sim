pub(crate) use sim_base::c_api::item_spell::c_item::c_item_is_item_in_range;
pub(crate) use sim_base::c_api::item_spell::c_item::item_guid_for_bag_slot;
pub(crate) use sim_base::c_api::item_spell::c_item::item_link_for_id;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_guid;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::item_spell::c_item::parse_item_id_key;
pub(crate) use sim_base::c_api::item_spell::c_item::parse_prefixed_id;
pub(crate) use sim_base::c_api::item_spell::c_item::spell_link_for_id;
