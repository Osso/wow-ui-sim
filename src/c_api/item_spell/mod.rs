mod c_container;
mod c_currency;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(in crate::c_api) use c_currency::is_in_hidden_category;
pub(crate) mod classic_item_catalog;
pub(crate) use c_currency::build_currency_link;
#[cfg(any(feature = "client-wrath", modern_retail_api))]
pub(crate) use c_currency::coin_text;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use c_currency::set_history;
pub(crate) use c_currency::{read_backpack_currency_entry, read_currency_list_entry};
mod c_equipment_set;
pub(crate) use c_equipment_set::{
    ChangedSlots, SetAvailability, owned_set_availability, publish_changes, use_equipment_set_by_id,
};
mod c_item;
pub(crate) mod cursor_slot_compatibility;
pub(crate) mod dressable_item;
mod gem_link_field;
pub(crate) mod helpers;
mod item_attachments;
pub(crate) mod item_bound;
pub(crate) mod item_cast;
pub(crate) mod item_charges;
pub mod item_child;
mod item_classifiers;
pub mod item_confirmations;
mod item_creation_context_data;
mod item_cursor_grid;
mod item_data_request;
mod item_drop_on_unit;
mod item_effects;
pub mod item_equip;
mod item_gem;
#[cfg(feature = "client-wrath")]
pub(crate) use item_gem::get_item_gem;
pub(crate) use item_gem::lookup_gem;
pub(crate) mod item_guid;
pub(crate) use item_guid::item_guid_at;
mod item_info_miss;
mod item_name_lookup;
mod item_pickup;
pub mod item_range;
mod item_set;
pub mod item_spec;
pub mod item_spec_derive;
mod item_type;
pub(crate) use item_type::equip_location_token;
pub(crate) mod item_limits;
#[cfg(not(feature = "client-wrath"))]
mod item_rules;
mod item_use;
mod item_use_by_name;
pub(crate) mod item_use_confirm;
pub(crate) mod limited_currency;
pub(crate) mod shown_effects;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) mod spell_item_condition;
#[cfg(modern_retail_api)]
mod spell_target_item;

use super::c_spell;
use super::c_spell_book;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[cfg(feature = "client-wrath")]
pub(crate) use c_container::c_container_get_bag_name;
pub(crate) use c_container::container_item_link;
pub(crate) use c_container::is_filtered_by_search;
#[cfg(feature = "client-wowforever")]
pub(crate) use c_container::{BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL, bag_slot_flag_is_set};
#[cfg(feature = "client-wrath")]
pub(crate) use c_container::{
    c_container_get_container_item_cooldown, c_container_get_item_durability,
    c_container_id_to_inventory_id, container_bag_item, container_item_look,
    is_container_slot_locked,
};
pub(crate) use c_container::{
    c_container_get_item_id, c_container_get_item_link, c_container_get_num_slots,
};
#[cfg(feature = "client-wrath")]
pub(crate) use c_item::c_item_is_equipped_item;
pub(crate) use c_item::format_spell_link;
pub(crate) use c_item::location_item;
pub(crate) use c_item::resolve_equipped_location_item;
pub(crate) use c_item::{
    c_item_get_item_id, c_item_get_item_info, c_item_is_consumable_item, c_item_is_equippable_item,
    c_item_is_item_in_range, item_guid_for_bag_slot, item_id_is_keystone, item_link_for_id,
    item_link_for_parsed, item_link_with_fields, parse_item_guid, parse_item_id_key,
    parse_prefixed_id, spell_link_for_id,
};
pub(crate) use gem_link_field::is_gem_item;
pub(crate) use helpers::current_item_upgrade_location;
pub(crate) use helpers::item_class_name;
pub(crate) use item_attachments::{equipped_from_bag_item, set_link_gem};
pub(crate) use item_cursor_grid::owned_item_shows_grid;
pub(crate) use item_effects::{get_item_spell, selected_use_spell, taught_spell};
#[cfg(feature = "client-wrath")]
pub(crate) use item_equip::equip_item_by_name;
pub(crate) use item_name_lookup::owned_item_id_by_name;
pub(crate) use item_use_by_name::use_item_by_id;
#[cfg(feature = "client-wrath")]
pub(crate) use item_use_by_name::use_item_by_name;
#[cfg(modern_retail_api)]
pub(crate) use spell_target_item::spell_target_item_id;

pub(crate) fn register_item_and_spell_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_item::register_c_item(state)?;
    super::item_quality_color::register(state)?;
    super::item_overlay::register(state)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::item_stats::register(state)?;
    // Forever 70707 ItemDocumentation.lua:1108.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::item_set_bonuses::register(state)?;
    c_container::register_c_item_upgrade(state)?;
    super::item_upgrade_eligibility::register(state)?;
    super::c_reforge::register(state)?;
    cursor_slot_compatibility::register_classic(state)?;
    #[cfg(modern_retail_api)]
    {
        cursor_slot_compatibility::register_profession_query(state)?;
        item_pickup::register_virtual_item(state)?;
    }
    c_container::register_c_container(state)?;
    c_currency::register_c_currency_info(state)?;
    c_equipment_set::register_c_equipment_set(state)?;
    c_currency::register_c_bank(state)?;
    c_spell::register_c_spell_surface(state)?;
    c_spell_book::register_c_spell_book(state)?;
    Ok(())
}

#[cfg(feature = "client-mists")]
pub(crate) fn register_mists_legacy_globals(state: &mut LuaState) -> LuaResult<()> {
    c_currency::register_mists_legacy_globals(state)
}
