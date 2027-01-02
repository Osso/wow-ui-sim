pub mod c_container;
pub mod c_currency;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub(in crate::c_api) use c_currency::is_in_hidden_category;
pub mod classic_item_catalog;
pub(crate) use c_currency::build_currency_link;
#[cfg(any(feature = "client-wrath", modern_retail_api))]
#[cfg(any(feature = "client-wrath", modern_retail_api))]
pub(crate) use c_currency::coin_text;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use c_currency::set_history;
pub(crate) use c_currency::{read_backpack_currency_entry, read_currency_list_entry};
pub mod c_equipment_set;
pub(crate) use c_equipment_set::ChangedSlots;
pub(crate) use c_equipment_set::SetAvailability;
pub(crate) use c_equipment_set::owned_set_availability;
pub(crate) use c_equipment_set::publish_changes;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use c_equipment_set::use_equipment_set_by_id;
pub mod c_item;
pub mod cursor_slot_compatibility;
pub mod dressable_item;
pub mod gem_link_field;
pub mod helpers;
pub mod item_attachments;
pub mod item_bound;
pub mod item_cast;
pub mod item_charges;
pub mod item_child;
mod item_classifiers;
pub mod item_confirmations;
mod item_creation_context_data;
mod item_data_request;
pub mod item_drop_on_unit;
pub mod item_effects;
pub mod item_equip;
pub mod item_gem;
pub(crate) use item_gem::lookup_gem;
pub mod item_guid;
pub(crate) use item_guid::item_guid_at;
mod item_info_miss;
pub mod item_name_lookup;
pub mod item_pickup;
pub mod item_range;
mod item_set;
pub mod item_spec;
pub mod item_spec_derive;
pub mod item_type;
pub(crate) use item_type::equip_location_token;
pub(crate) mod item_limits;
#[cfg(not(feature = "client-wrath"))]
pub mod item_rules;
mod item_use;
pub mod item_use_by_name;
pub mod item_use_confirm;
pub mod limited_currency;
pub mod shown_effects;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod spell_item_condition;
pub mod spell_target_item;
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
pub(crate) use c_item::c_item_get_item_id;
pub(crate) use c_item::item_guid_for_bag_slot;
pub(crate) use c_item::item_link_for_id;
pub(crate) use c_item::item_link_with_fields;
pub(crate) use c_item::location_item;
pub(crate) use c_item::parse_item_guid;
pub(crate) use c_item::parse_item_id_key;
pub(crate) use c_item::parse_prefixed_id;
pub(crate) use c_item::resolve_equipped_location_item;
pub(crate) use gem_link_field::is_gem_item;
pub(crate) use helpers::current_item_upgrade_location;
pub(crate) use item_attachments::{equipped_from_bag_item, new_link, set_link_gem};
pub(crate) use item_effects::get_item_spell;
#[cfg(feature = "client-mists")]
use rilua::LuaResult;
#[cfg(feature = "client-mists")]
use rilua::vm::state::LuaState;

#[cfg(feature = "client-mists")]
pub fn register_mists_legacy_globals(state: &mut LuaState) -> LuaResult<()> {
    c_currency::register_mists_legacy_globals(state)
}
