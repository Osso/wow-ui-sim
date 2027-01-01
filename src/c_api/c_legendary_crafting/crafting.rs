//! The powers for an item, the preview and the craft request of the runeforge window.
//!
//! VERIFIED (clean-room 508-A): the arguments, and what each function prepares. The filters and the
//! text of a modifier are INFERRED, see `docs/specs/runeforge-catalog-quotes.md`.

use super::LEGENDARY_CRAFT_SPELL_ID;
use super::push_ids;
use crate::c_api::item_location::read_numeric_item_slot;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::combat_verbs::targeting_cursor::cast_waiting;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
pub(super) use sim_items::c_api::c_legendary_crafting::crafting::FILTER_UNAVAILABLE;
pub(super) use sim_items::c_api::c_legendary_crafting::crafting::STATE_AVAILABLE;
pub(super) use sim_items::c_api::c_legendary_crafting::crafting::STATE_UNAVAILABLE;
use sim_items::c_api::c_legendary_crafting::crafting::base_item_slot_name;
use sim_items::c_api::c_legendary_crafting::crafting::get_component_info;
use sim_items::c_api::c_legendary_crafting::crafting::get_item_preview_info;
use sim_items::c_api::c_legendary_crafting::crafting::get_modifier_info;
use sim_items::c_api::c_legendary_crafting::crafting::make_craft_description;
pub(super) use sim_items::c_api::c_legendary_crafting::crafting::passes_filter;
use sim_items::c_api::c_legendary_crafting::crafting::required_table;
use sim_items::c_api::c_legendary_crafting::crafting::upgrade_legendary;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let functions: &[(&str, rilua::RustFn)] = &[
        ("GetRuneforgePowers", get_powers),
        ("GetRuneforgeLegendaryComponentInfo", get_component_info),
        ("GetRuneforgeItemPreviewInfo", get_item_preview_info),
        ("GetRuneforgeModifierInfo", get_modifier_info),
        ("MakeRuneforgeCraftDescription", make_craft_description),
        ("CraftRuneforgeLegendary", craft_legendary),
        ("UpgradeRuneforgeLegendary", upgrade_legendary),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// INFERRED: the primary powers fit the specialization and the covenant, as in the query that the
/// stock window makes without an item (`Blizzard_RuneforgeFrame.lua:390`).
fn get_powers(state: &mut LuaState) -> LuaResult<u32> {
    let slot = base_item_slot_name(state)?;
    let filter = Option::<i32>::from_stack(state, 2)?.unwrap_or_default();
    let (primary, other): (Vec<_>, Vec<_>) = {
        let sim = borrow_state(state)?;
        super::catalog::powers(&sim)
            .iter()
            .filter(|power| passes_filter(power, filter))
            .filter(|power| slot.as_ref().is_none_or(|slot| power.slots.contains(slot)))
            .map(|power| {
                let fits = power.matches_spec && power.matches_covenant;
                (power.runeforge_power_id, fits)
            })
            .partition(|&(_, fits)| fits)
    };
    push_ids(state, primary.into_iter().map(|(id, _)| id).collect())?;
    push_ids(state, other.into_iter().map(|(id, _)| id).collect())?;
    Ok(2)
}

/// VERIFIED (508-A): the craft is a cast of spell 288097. The simulated server makes no item.
fn craft_legendary(state: &mut LuaState) -> LuaResult<u32> {
    let description = required_table(state, 1, "CraftRuneforgeLegendary")?;
    let base_item = table_get(state, description, "baseItem");
    let place = read_numeric_item_slot(state, base_item);
    let has_item = {
        let sim = borrow_state(state)?;
        place.is_some_and(|place| place.item_id(&sim).is_some())
    };
    if has_item {
        // The spell takes an item, and the description names it. So the cast does not wait for a click.
        execute_spell_on_optional_unit(state, LEGENDARY_CRAFT_SPELL_ID, None)?;
        cast_waiting(state, None)?;
    }
    Ok(0)
}
