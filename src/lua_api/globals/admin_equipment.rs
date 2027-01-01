pub(super) use sim_items::lua_api::globals::admin_equipment::equip_item;
pub(super) use sim_items::lua_api::globals::admin_equipment::set_equipped_item_durability;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_equipped_item_guid;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_hit_modifier;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_offhand_hit_modifier;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_player_block_chance;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_player_defense_modifier;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_player_dodge_chance;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_player_parry_chance;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_ranged_hit_modifier;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_items::lua_api::globals::admin_equipment::set_spell_hit_modifier;
pub(super) use sim_items::lua_api::globals::admin_equipment::unequip_item;
