//! The powers for an item, the preview and the craft request of the runeforge window.
//!
//! VERIFIED (clean-room 508-A): the arguments, and what each function prepares. The filters and the
//! text of a modifier are INFERRED, see `docs/specs/runeforge-catalog-quotes.md`.

use super::{
    LEGENDARY_CRAFT_SPELL_ID, RuneforgePower, missing_observation, owned_item_id, push_ids,
    push_record,
};
use crate::c_api::global_val;
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::{equip_location_token, item_guid_at};
use crate::c_api::item_upgrade_preview::owned_level;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::combat_verbs::targeting_cursor::cast_waiting;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
    val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

/// `Enum.RuneforgePowerFilter`; a missing filter is `All` (INFERRED).
const FILTER_RELEVANT: i32 = 1;
const FILTER_AVAILABLE: i32 = 2;
pub(super) const FILTER_UNAVAILABLE: i32 = 3;

/// `Enum.RuneforgePowerState`.
pub(super) const STATE_AVAILABLE: u32 = 0;
pub(super) const STATE_UNAVAILABLE: u32 = 1;
const STATE_INVALID: u32 = 2;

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

pub(super) fn passes_filter(power: &RuneforgePower, filter: i32) -> bool {
    match filter {
        FILTER_RELEVANT => power.state != STATE_INVALID,
        FILTER_AVAILABLE => power.state == STATE_AVAILABLE,
        FILTER_UNAVAILABLE => power.state == STATE_UNAVAILABLE,
        _ => true,
    }
}

/// The localized name of the slot of the item in argument 1; `None` without an item.
fn base_item_slot_name(state: &mut LuaState) -> LuaResult<Option<String>> {
    let Some(item) = owned_item_id(state, 1)? else {
        return Ok(None);
    };
    let inventory_type = borrow_state(state)?
        .item_info(item)
        .map_or(0, |item| item.inventory_type);
    let name = global_val(state, equip_location_token(inventory_type));
    Ok(Some(val_to_string(state, name).unwrap_or_default()))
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

fn get_component_info(state: &mut LuaState) -> LuaResult<u32> {
    let item = owned_item_id(state, 1)?.ok_or_else(|| missing_observation("legendary item"))?;
    let components = borrow_state(state)?
        .runeforge_availability
        .components
        .get(&item)
        .cloned()
        .ok_or_else(|| missing_observation("components"))?;
    push_record(state, components)
}

/// UNKNOWN: how the modifiers change the item, so the preview is the base item as it is.
fn get_item_preview_info(state: &mut LuaState) -> LuaResult<u32> {
    Option::<u32>::from_stack(state, 2)?;
    let location = stack_val(state, 1);
    let place = read_numeric_item_slot(state, location);
    let Some((guid, level, name)) = place.map_or(Ok(None), |place| preview(state, place))? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table(state);
    let guid = create_string(state, &guid);
    let name = create_string(state, name);
    table_set(state, info, "itemGUID", guid);
    table_set(state, info, "itemLevel", Val::Num(f64::from(level)));
    table_set(state, info, "itemName", name);
    state.push(info);
    Ok(1)
}

fn preview(state: &LuaState, place: ItemSlot) -> LuaResult<Option<(String, u32, &'static str)>> {
    let mut sim = borrow_state_mut(state)?;
    let Some(item) = place.item_id(&sim).and_then(|item| sim.item_info(item)) else {
        return Ok(None);
    };
    let level = owned_level(&sim, place).unwrap_or(u32::from(item.item_level));
    Ok(item_guid_at(&mut sim, place).map(|guid| (guid, level, item.name)))
}

/// INFERRED: the name is that of the modifier item. UNKNOWN: the text rules, so no line is given.
fn get_modifier_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 3)?;
    let modifiers = required_table(state, 4, "GetRuneforgeModifierInfo")?;
    let modifier = array_value(state, modifiers, index);
    let name = match modifier {
        Val::Num(item) => borrow_state(state)?.item_info(item as u32),
        _ => None,
    };
    let name = create_string(state, name.map_or("", |item| item.name));
    state.push(name);
    let description = create_table(state);
    state.push(description);
    Ok(2)
}

fn array_value(state: &LuaState, array: Val, index: u32) -> Val {
    let Val::Table(array) = array else {
        return Val::Nil;
    };
    let array = state.gc.tables.get(array);
    array.map_or(Val::Nil, |array| array.get_int(i64::from(index)))
}

fn required_table(state: &LuaState, index: i32, function: &str) -> LuaResult<Val> {
    match stack_val(state, index) {
        table @ Val::Table(_) => Ok(table),
        _ => Err(runtime_error(format!(
            "C_LegendaryCrafting.{function}: expected a table as argument {index}"
        ))),
    }
}

fn make_craft_description(state: &mut LuaState) -> LuaResult<u32> {
    let base_item = required_table(state, 1, "MakeRuneforgeCraftDescription")?;
    let power = u32::from_stack(state, 2)?;
    let modifiers = required_table(state, 3, "MakeRuneforgeCraftDescription")?;
    let description = create_table(state);
    table_set(state, description, "baseItem", base_item);
    table_set(
        state,
        description,
        "runeforgePowerID",
        Val::Num(f64::from(power)),
    );
    table_set(state, description, "modifiers", modifiers);
    state.push(description);
    Ok(1)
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

/// VERIFIED (508-A): only a request to the server; the client reports no upgrade by itself.
fn upgrade_legendary(state: &mut LuaState) -> LuaResult<u32> {
    required_table(state, 1, "UpgradeRuneforgeLegendary")?;
    required_table(state, 2, "UpgradeRuneforgeLegendary")?;
    Ok(0)
}
