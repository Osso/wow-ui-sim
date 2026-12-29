//! Local tracking membership and documented tracking limits.
use super::ContentTrackingState;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

// ContentTrackingTypesDocumentation.lua (both profiles).
pub(super) const ACHIEVEMENT: u32 = 2;
const MAX_ACHIEVEMENTS: usize = 10;
const MAX_COLLECTABLES: usize = 15;
const UNTRACKABLE: i32 = 0;
const MAX_TRACKED: i32 = 1;
const ALREADY_TRACKED: i32 = 2;

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "StartTracking", start)?;
    table_set_rust_fn_static(state, ns, "StopTracking", stop)?;
    table_set_rust_fn_static(state, ns, "ToggleTracking", toggle)
}

fn start(state: &mut LuaState) -> LuaResult<u32> {
    let key = super::catalog::read_key(state)?;
    start_key(state, key)
}

fn start_key(state: &mut LuaState, key: (u32, i32)) -> LuaResult<u32> {
    let error = {
        let mut sim = borrow_state_mut(state)?;
        if is_disabled(&sim, key.0) {
            Some(UNTRACKABLE)
        } else {
            insert_tracking(&mut sim.content_tracking, key)
        }
    };
    if let Some(error) = error {
        state.push(Val::Num(f64::from(error)));
        return Ok(1);
    }
    dispatch_change(state, key, true);
    state.push(Val::Nil);
    Ok(1)
}

/// VERIFIED on Forever (clean room 403): with game rule 228, `StartTracking` of an achievement
/// gives error 0 and `StopTracking` does nothing.
fn is_disabled(sim: &SimState, kind: u32) -> bool {
    kind == ACHIEVEMENT
        && sim
            .game_rules
            .fixed_rule_value(228, "TrackAchievementsDisabled")
            != 0
}

fn insert_tracking(model: &mut ContentTrackingState, (kind, id): (u32, i32)) -> Option<i32> {
    if !model
        .catalog
        .trackables
        .iter()
        .any(|row| row.key() == (kind, id))
        || (kind != ACHIEVEMENT && !model.collectable_source_tracking_enabled)
    {
        return Some(UNTRACKABLE);
    }
    let tracked = model.tracked_ids_by_type.get(&kind);
    if tracked.is_some_and(|ids| ids.contains(&id)) {
        return Some(ALREADY_TRACKED);
    }
    if at_limit(model, kind) {
        return Some(MAX_TRACKED);
    }
    model.tracked_ids_by_type.entry(kind).or_default().push(id);
    None
}

fn at_limit(model: &ContentTrackingState, kind: u32) -> bool {
    if kind == ACHIEVEMENT {
        return model.tracked_ids_by_type.get(&kind).map_or(0, Vec::len) >= MAX_ACHIEVEMENTS;
    }
    let count: usize = model
        .tracked_ids_by_type
        .iter()
        .filter(|(kind, _)| **kind != ACHIEVEMENT)
        .map(|(_, ids)| ids.len())
        .sum();
    count >= MAX_COLLECTABLES
}

fn stop(state: &mut LuaState) -> LuaResult<u32> {
    let key = super::catalog::read_key(state)?;
    let _reason = u32::from_stack(state, 3)?;
    stop_key(state, key)?;
    Ok(0)
}

fn stop_key(state: &mut LuaState, (kind, id): (u32, i32)) -> LuaResult<()> {
    let changed = {
        let mut host = borrow_state_mut(state)?;
        if is_disabled(&host, kind) {
            return Ok(());
        }
        host.content_tracking
            .tracked_ids_by_type
            .get_mut(&kind)
            .is_some_and(|ids| {
                let before = ids.len();
                ids.retain(|value| *value != id);
                before != ids.len()
            })
    };
    if changed {
        dispatch_change(state, (kind, id), false);
    }
    Ok(())
}

fn toggle(state: &mut LuaState) -> LuaResult<u32> {
    let key = super::catalog::read_key(state)?;
    let _reason = u32::from_stack(state, 3)?;
    let tracked = borrow_state(state)?
        .content_tracking
        .tracked_ids_by_type
        .get(&key.0)
        .is_some_and(|ids| ids.contains(&key.1));
    if tracked {
        stop_key(state, key)?;
        state.push(Val::Nil);
        Ok(1)
    } else {
        start_key(state, key)
    }
}

fn dispatch_change(state: &mut LuaState, (kind, id): (u32, i32), tracked: bool) {
    fire_named_event_state(
        state,
        "CONTENT_TRACKING_UPDATE",
        &[
            Val::Num(f64::from(kind)),
            Val::Num(f64::from(id)),
            Val::Bool(tracked),
        ],
    );
    fire_named_event_state(state, "CONTENT_TRACKING_LIST_UPDATE", &[]);
}
