//! Camelot quest sharing: supplied record flags and outgoing requests, not delivery.
use super::{QuestLogIndexKind, classify_quest_log_index};
use crate::lua_api::globals::group_queries::active_party_count;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::Val;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;

#[cfg(feature = "client-wowforever")]
const PUSHABLE: u32 = 1 << 3; // R88h156: 70707 ready quest-record flags.

pub(super) fn register_legacy_command(state: &mut LuaState) -> LuaResult<()> {
    // QuestMapFrame.lua:1450–1453 passes the displayed quest's log index.
    table_set_rust_fn_static(state, state.global, "QuestLogPushQuest", push_quest)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetQuestShareFlags", set_share_flags)?;
    #[cfg(feature = "retail-12-1-5")]
    let builder = builder.set_function("SetQuestShareable", set_quest_shareable)?;
    builder.set_function("GetLastQuestShareRequest", last_share_request)
}

#[cfg(feature = "retail-12-1-5")]
fn set_quest_shareable(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let shareable = bool::from_stack(state, 2)?;
    if id <= 0 {
        return Err(runtime_error(
            "SetQuestShareable: expected a positive quest ID",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    let ids = &mut sim.quest_log_entries.pushable_quest_ids;
    if shareable {
        ids.insert(id);
    } else {
        ids.remove(&id);
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn set_share_flags(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let flags = u32::from_stack(state, 2)?;
    if id <= 0 {
        return Err(runtime_error(
            "SetQuestShareFlags: expected a positive quest ID",
        ));
    }
    borrow_state_mut(state)?
        .quest_log_entries
        .share_flags
        .insert(id, flags);
    Ok(0)
}

pub(crate) fn is_pushable_quest(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let allowed = is_pushable_id(&borrow_state(state)?.quest_log_entries, id);
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(crate) fn selected_quest_is_pushable(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let selected = sim
        .selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok());
    Ok(selected.is_some_and(|id| is_pushable_id(&sim.quest_log_entries, id)))
}

#[cfg(feature = "retail-12-1-5")]
fn is_pushable_id(log: &QuestLogState, id: i32) -> bool {
    log.pushable_quest_ids.contains(&id)
}

#[cfg(feature = "client-wowforever")]
fn is_pushable_id(log: &QuestLogState, id: i32) -> bool {
    log.share_flags
        .get(&id)
        .is_some_and(|flags| flags & PUSHABLE != 0)
}

fn push_quest(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    if active_party_count(state)? == 0 {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let log = &mut sim.quest_log_entries;
    if let Some(QuestLogIndexKind::Quest(entry)) = classify_quest_log_index(log, index) {
        let id = log.entries[entry].quest_id;
        if is_pushable_id(log, id) {
            log.last_share_request = Some(id);
        }
    }
    Ok(0)
}

fn last_share_request(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.quest_log_entries.last_share_request;
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
