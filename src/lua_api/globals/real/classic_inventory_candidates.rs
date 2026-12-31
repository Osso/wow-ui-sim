//! Items for the slot flyout of the character window, and their gems, on Wrath, Mists, Era and
//! Anniversary (docs/specs/wrath-inventory-slot-candidates.md).

use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
use crate::lua_api::globals::missing_surface::professions::primary_profession_skill_lines;
use crate::lua_api::methods::{borrow_state, table_set_num};
use crate::lua_api::state::SimState;
#[cfg(classic_client_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

// Constants.lua of each of these clients defines the location flags and bag shift.
const PLAYER_LOCATION: i32 = 0x0010_0000;
const BAG_LOCATION: i32 = 0x0020_0000;
const BAG_SHIFT: u32 = 8;

/// Every worn and carried item that the slot takes. INFERRED: its type decides; the bank is out.
fn slot_candidates(sim: &SimState, slot: i32, primaries: [Option<i32>; 2]) -> Vec<(i32, u32)> {
    let fits =
        |item_id: u32| equipment_slots(sim, item_id, primaries).any(|accepted| accepted == slot);
    let equipped = sim
        .player
        .equipped_items
        .iter()
        .filter(|(worn_slot, item)| (1..=19).contains(*worn_slot) && fits(item.item_id))
        .map(|(&worn_slot, item)| (PLAYER_LOCATION + worn_slot, item.item_id));
    let carried = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| (0..=4).contains(bag) && fits(item.item_id))
        .map(|(&(bag, bag_slot), item)| {
            let location = PLAYER_LOCATION + BAG_LOCATION + (bag << BAG_SHIFT) + bag_slot;
            (location, item.item_id)
        });
    equipped.chain(carried).collect()
}

fn get_inventory_items_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(slot) = stack_val(state, 1) else {
        return Err(runtime_error(
            "GetInventoryItemsForSlot requires a numeric slot",
        ));
    };
    if !(1.0..=19.0).contains(&slot) {
        return Ok(0);
    }
    let Val::Table(table) = stack_val(state, 2) else {
        return Err(runtime_error(
            "GetInventoryItemsForSlot requires an item table",
        ));
    };
    let primaries = primary_profession_skill_lines(state);
    let candidates = slot_candidates(&*borrow_state(state)?, slot as i32, primaries);
    for (location, item_id) in candidates {
        table_set_num(
            state,
            table,
            f64::from(location),
            Val::Num(f64::from(item_id)),
        );
    }
    state.push(Val::Table(table));
    Ok(1)
}

fn get_inventory_item_gems(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let gems = borrow_state(state)?
        .player
        .equipped_items
        .get(&slot)
        .map(|item| item.gem_ids())
        .unwrap_or_default();
    Ok(push_gems(state, gems))
}

fn push_gems(state: &mut LuaState, gems: [u32; 3]) -> u32 {
    let count = gems.iter().rposition(|&id| id != 0).map_or(0, |i| i + 1);
    for &id in &gems[..count] {
        state.push(if id == 0 {
            Val::Nil
        } else {
            Val::Num(f64::from(id))
        });
    }
    count as u32
}

fn bag_location(state: &mut LuaState) -> LuaResult<(i32, i32)> {
    Ok((i32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

fn get_container_item_gems(state: &mut LuaState) -> LuaResult<u32> {
    let location = bag_location(state)?;
    let gems = borrow_state(state)?
        .bag_items
        .get(&location)
        .map(|item| crate::c_api::item_spell::equipped_from_bag_item(item).gem_ids())
        .unwrap_or_default();
    Ok(push_gems(state, gems))
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetInventoryItemsForSlot",
        get_inventory_items_for_slot,
    )?;
    LuaApiMut::register_function(lua, "GetInventoryItemGems", get_inventory_item_gems)?;
    register_container_queries(lua)
}

#[cfg(feature = "client-wrath")]
fn register_container_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetContainerItemCooldown",
        crate::c_api::item_spell::c_container_get_container_item_cooldown,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetContainerItemDurability",
        crate::c_api::item_spell::c_container_get_item_durability,
    )?;
    LuaApiMut::register_function(lua, "GetContainerItemGems", get_container_item_gems)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_container_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let container = crate::c_api::ensure_namespace(state, "C_Container")?;
    table_set_rust_fn_static(
        state,
        container,
        "GetContainerItemGems",
        get_container_item_gems,
    )
}
