//! Wrath loot globals over the loot slot model.
//!
//! Consumer: Wrath `LootFrame.lua`.

use super::super::flag;
use crate::c_api::c_loot::claim_slot;
use crate::lua_api::globals::real::group_loot::request_slot;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::LootSlot;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `INV_Misc_Coin_01`.
const COIN_ICON_FILE_ID: u32 = 133_784;

fn slot_at(state: &mut LuaState) -> LuaResult<Option<LootSlot>> {
    let index = slot_index(state)?;
    let sim = borrow_state(state)?;
    Ok(index.and_then(|index| sim.loot_slot_at(index).cloned()))
}

pub(super) fn loot_slot_is_item(state: &mut LuaState) -> LuaResult<u32> {
    let is_item = matches!(slot_at(state)?, Some(LootSlot::Item(_)));
    state.push(flag(is_item));
    Ok(1)
}

pub(super) fn loot_slot_is_coin(state: &mut LuaState) -> LuaResult<u32> {
    let is_coin = matches!(slot_at(state)?, Some(LootSlot::Coin { .. }));
    state.push(flag(is_coin));
    Ok(1)
}

/// texture, name, quantity, quality, locked.
pub(super) fn get_loot_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    match slot_at(state)? {
        Some(LootSlot::Item(item)) => {
            let Some(info) = borrow_state(state)?.item_info(item.item_id) else {
                return Ok(0);
            };
            let icon = info.icon_file_data_id;
            let count = f64::from(item.stack_count.max(1));
            push_slot(state, icon, info.name, (count, f64::from(info.quality)))
        }
        Some(LootSlot::Coin { copper }) => {
            // INFERRED: the money row lists each coin on its own line.
            let text = crate::c_api::item_spell::coin_text(state, copper as u64, "\n");
            push_slot(state, COIN_ICON_FILE_ID, &text, (0.0, 0.0))
        }
        _ => Ok(0),
    }
}

fn push_slot(
    state: &mut LuaState,
    icon: u32,
    name: &str,
    (quantity, quality): (f64, f64),
) -> LuaResult<u32> {
    let name = create_string(state, name);
    push_texture(state, icon);
    state.push(name);
    state.push(Val::Num(quantity));
    state.push(Val::Num(quality));
    state.push(Val::Nil);
    Ok(5)
}

pub(super) fn slot_index(state: &LuaState) -> LuaResult<Option<usize>> {
    Ok(usize::try_from(i64::from_stack(state, 1)? - 1).ok())
}

/// Takes the slot, or asks first. The last slot closes the window.
pub(super) fn loot_slot(state: &mut LuaState) -> LuaResult<u32> {
    take(state, request_slot)
}

/// The answer to the question of `LOOT_BIND_CONFIRM`.
pub(super) fn confirm_loot_slot(state: &mut LuaState) -> LuaResult<u32> {
    take(state, claim_slot)
}

fn take(
    state: &mut LuaState,
    take_slot: fn(&mut LuaState, usize) -> LuaResult<()>,
) -> LuaResult<u32> {
    let Some(index) = slot_index(state)? else {
        return Ok(0);
    };
    if borrow_state(state)?.loot_slot_at(index).is_none() {
        return Ok(0);
    }
    take_slot(state, index)?;
    close_empty_window(state)
}

pub(super) fn close_empty_window(state: &mut LuaState) -> LuaResult<u32> {
    if !borrow_state(state)?.loot_frame_open {
        dispatch_event_now(state, "LOOT_CLOSED", &[])?;
    }
    Ok(0)
}
