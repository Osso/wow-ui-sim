#[cfg(feature = "client-mists")]
pub(crate) use sim_items::c_api::item_spell::register_mists_legacy_globals;
mod c_container;
mod c_currency;
mod c_equipment_set;
pub(crate) mod classic_item_catalog;
pub(crate) use c_equipment_set::use_equipment_set_by_id;
mod c_item;
pub(crate) mod cursor_slot_compatibility;
pub(crate) mod dressable_item;
pub(crate) mod helpers;
pub(crate) mod item_cast;
pub(crate) mod item_charges;
pub mod item_child;
pub mod item_confirmations;
mod item_drop_on_unit;
mod item_effects;
pub mod item_equip;
mod item_gem;
#[cfg(feature = "client-wrath")]
pub(crate) use item_gem::get_item_gem;
pub(crate) mod item_guid;
mod item_pickup;
pub mod item_range;
pub mod item_spec;
pub mod item_spec_derive;
mod item_type;
#[cfg(modern_retail_api)]
pub(crate) use item_type::equip_location_token;
#[cfg(not(feature = "client-wrath"))]
mod item_rules;
mod item_use_by_name;
pub(crate) mod item_use_confirm;
pub(crate) mod limited_currency;
pub(crate) mod shown_effects;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) mod spell_item_condition;
mod spell_target_item;

use super::c_spell;
use super::c_spell_book;
pub(crate) use c_container::container_item_link;
pub(crate) use c_item::c_item_get_item_info;
pub(crate) use c_item::c_item_is_consumable_item;
pub(crate) use c_item::c_item_is_equippable_item;
#[cfg(feature = "client-wrath")]
pub(crate) use c_item::c_item_is_equipped_item;
pub(crate) use c_item::item_guid_for_bag_slot;
pub(crate) use c_item::item_link_for_parsed;
pub(crate) use c_item::parse_item_guid;
pub(crate) use c_item::parse_item_id_key;
#[cfg(all(
    any(feature = "retail-12-0-5", feature = "client-wowforever"),
    feature = "retail-12-0-5"
))]
pub(crate) use c_item::parse_prefixed_id;
pub(crate) use helpers::current_item_upgrade_location;
pub(crate) use helpers::item_class_name;
pub(crate) use item_effects::get_item_spell;
pub(crate) use item_effects::selected_use_spell;
#[cfg(feature = "client-wrath")]
pub(crate) use item_equip::equip_item_by_name;
pub(crate) use item_use_by_name::use_item_by_id;
#[cfg(feature = "client-wrath")]
pub(crate) use item_use_by_name::use_item_by_name;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use spell_target_item::spell_target_item_id;

pub(crate) fn register_item_and_spell_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_item::register_c_item(state)?;
    super::item_quality_color::register(state)?;
    super::item_overlay::register(state)?;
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
