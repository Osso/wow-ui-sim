//! Old loot, trade and tabard globals of every client except Wrath that no stock file calls.
//!
//! Evidence: clean-room answer 651h. The loot slots have no source and no master loot roll, and a
//! trade has no currency offer.

use crate::c_api::c_texture::is_texture;
use crate::c_api::helpers::{checked, set_table_array};
use crate::lua_api::globals::real::portraits::apply_portrait_file;
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::globals::state_backed_queries::{LootSlotDisplay, loot_slot_display};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("GetLootInfo", loot_info),
    ("GetLootSourceInfo", loot_source_info),
    #[cfg(modern_retail_api)]
    ("CancelMasterLootRoll", cancel_master_loot_roll),
    ("SetLootPortrait", set_loot_portrait),
    #[cfg(modern_retail_api)]
    ("GetPlayerTradeCurrency", no_trade_currency),
    #[cfg(modern_retail_api)]
    ("GetTargetTradeCurrency", no_trade_currency),
    // The client asks the server for the tabard designer.
    ("GetTabardInfo", checked::<()>),
];

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    for (name, function) in FUNCTIONS {
        LuaApiMut::register_function(lua, name, *function)?;
    }
    Ok(())
}

/// One row for each slot of the loot window. Field names: public wiki. VERIFIED: the client writes
/// nine fields; the names of the two others are UNKNOWN.
fn loot_info(state: &mut LuaState) -> LuaResult<u32> {
    let slots: Vec<LootSlotDisplay> = {
        let sim = borrow_state(state)?;
        let open = (0..sim.loot_slots.len()).filter_map(|index| sim.loot_slot_at(index));
        open.map(|slot| loot_slot_display(&sim, slot)).collect()
    };
    let rows = create_table(state);
    state.push(rows);
    for (index, slot) in (1..).zip(slots) {
        let row = create_table(state);
        set_table_array(state, rows, index, row);
        let item = create_string(state, &slot.name);
        table_set(state, row, "item", item);
        for (field, number) in [
            ("texture", f64::from(slot.texture)),
            ("quantity", f64::from(slot.quantity)),
            ("quality", f64::from(slot.quality)),
        ] {
            table_set(state, row, field, Val::Num(number));
        }
        for field in ["locked", "isQuestItem", "roll"] {
            table_set(state, row, field, Val::Bool(false));
        }
    }
    Ok(1)
}

/// `GetLootSourceInfo(slot) -> guid, quantity, ...`; nil for the source that is not known.
fn loot_source_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = usage_integer(state, "Usage: GetLootSourceInfo(slot)")?;
    let quantity = {
        let sim = borrow_state(state)?;
        let index = usize::try_from(slot).ok();
        let index = index.and_then(|slot| slot.checked_sub(1));
        let found = index.and_then(|index| sim.loot_slot_at(index));
        found.map(|slot| loot_slot_display(&sim, slot).quantity)
    };
    let Some(quantity) = quantity else {
        return Ok(0);
    };
    state.push(Val::Nil);
    state.push(Val::Num(quantity.into()));
    Ok(2)
}

#[cfg(modern_retail_api)]
fn cancel_master_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: CancelMasterLootRoll(slot)")?;
    Ok(0)
}

/// VERIFIED: without a source the texture gets the fallback picture and the result is false.
fn set_loot_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    if !is_texture(state, texture)? {
        return Err(plain_usage_error(state, "Usage: SetLootPortrait(texture)"));
    }
    apply_portrait_file(state, texture, None)?;
    state.push(Val::Bool(false));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn no_trade_currency(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(2)
}
