//! 3.3.5 commands of the local account: status, broadcast, reports and blocks.
//! No Battle.net server is contacted. INFERRED from the stock Wrath callers; no Wrath
//! image was available. See `docs/specs/wrath-battle-net-friends.md`.

use crate::c_api::c_battle_net::{Presence, blocked, outgoing, set_presence};
use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::BnetBlockedEntry;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 11] = [
        ("BNSetAFK", set_afk),
        ("BNSetDND", set_dnd),
        ("BNSetCustomMessage", set_custom_message),
        ("BNReportPlayer", report_player),
        ("BNSetBlocked", blocked::set_blocked),
        ("BNSetToonBlocked", set_toon_blocked),
        ("BNIsToonBlocked", is_toon_blocked),
        ("BNGetNumBlockedToons", num_blocked_toons),
        ("BNGetBlockedToonInfo", blocked_toon_info),
        ("BNGetSelectedToonBlock", selected_toon_block),
        ("BNSetSelectedToonBlock", set_selected_toon_block),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

fn set_afk(state: &mut LuaState) -> LuaResult<u32> {
    set_presence(state, Presence::Afk)
}

fn set_dnd(state: &mut LuaState) -> LuaResult<u32> {
    set_presence(state, Presence::Dnd)
}

/// The legacy global returns nothing.
fn set_custom_message(state: &mut LuaState) -> LuaResult<u32> {
    outgoing::set_custom_message(state)?;
    Ok(0)
}

fn report_player(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let report_type = String::from_stack(state, 2)?;
    let comment = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    let report = (id, report_type, comment);
    borrow_state_mut(state)?
        .legacy_bnet
        .player_reports
        .push(report);
    Ok(0)
}

/// The character or account name behind a presence ID.
fn presence_name(sim: &SimState, id: i32) -> Option<String> {
    let mut toons = sim.bnet_friends.iter().flat_map(|f| &f.game_accounts);
    if let Some(toon) = toons.find(|toon| toon.game_account_id == id) {
        return Some(toon.character_name.clone());
    }
    let friend = sim.bnet_friends.iter().find(|f| f.bnet_account_id == id);
    friend.map(|f| f.account_name.clone()).or_else(|| {
        let invite = sim.bnet_friend_invites.iter().find(|i| i.invite_id == id);
        invite.map(|i| i.account_name.clone())
    })
}

fn block_position(sim: &SimState, id: i32) -> Option<usize> {
    let toons = &sim.legacy_bnet.blocked_toons;
    toons.iter().position(|entry| entry.blocked_id == id)
}

/// An ID without a known name adds no row. The result: did the list change?
fn update_toon_block(sim: &mut SimState, id: i32, blocked: bool) -> bool {
    match (block_position(sim, id), blocked) {
        (Some(index), false) => {
            sim.legacy_bnet.blocked_toons.remove(index);
            if sim.legacy_bnet.selected_toon_block == Some(id) {
                sim.legacy_bnet.selected_toon_block = None;
            }
            true
        }
        (None, true) => {
            let Some(name) = presence_name(sim, id) else {
                return false;
            };
            let entry = BnetBlockedEntry {
                blocked_id: id,
                name,
            };
            sim.legacy_bnet.blocked_toons.push(entry);
            true
        }
        _ => false,
    }
}

fn set_toon_blocked(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let blocked = bool::from_stack(state, 2)?;
    let changed = update_toon_block(&mut *borrow_state_mut(state)?, id, blocked);
    if changed {
        dispatch_event_now(state, "BN_BLOCK_LIST_UPDATED", &[])?;
    }
    Ok(0)
}

fn is_toon_blocked(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let found = block_position(&*borrow_state(state)?, id).is_some();
    state.push(Val::Bool(found));
    Ok(1)
}

fn num_blocked_toons(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.legacy_bnet.blocked_toons.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn toon_block_at(sim: &SimState, index: i32) -> Option<&BnetBlockedEntry> {
    let offset = usize::try_from(index).ok()?.checked_sub(1)?;
    sim.legacy_bnet.blocked_toons.get(offset)
}

fn blocked_toon_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let entry = toon_block_at(&*borrow_state(state)?, index).cloned();
    let Some(entry) = entry else { return Ok(0) };
    let name = create_string(state, &entry.name);
    state.push(Val::Num(f64::from(entry.blocked_id)));
    state.push(name);
    Ok(2)
}

/// 0 when no blocked character is selected.
fn selected_toon_block(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let sim = borrow_state(state)?;
        let selected = sim.legacy_bnet.selected_toon_block;
        selected
            .and_then(|id| block_position(&sim, id))
            .map_or(0, |offset| offset + 1)
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn set_selected_toon_block(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let selected = toon_block_at(&sim, index).map(|entry| entry.blocked_id);
    sim.legacy_bnet.selected_toon_block = selected;
    Ok(0)
}
