//! Forever 70707 PingManagerSecureDocumentation.lua:131,149.
//! INFERRED: supplied world intersection at a cursor location replaces unavailable geometry.
use super::sends::{
    FAILED_GENERIC, PingPendingTarget, SendResult, push_result, send_hit_test_ping,
};
use super::targeting::read_cursor_position;
use crate::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone)]
struct WorldHit {
    cursor: (f32, f32),
    target: PingPendingTarget,
}

#[derive(Debug, Default)]
pub struct WorldHits(Vec<WorldHit>);

// PingConstantsDocumentation.lua:37–48.
const TARGET_OK: f64 = 0.0;
const TARGET_FAILED: f64 = 1.0;

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "SetHitTestPingTarget", select_target)?;
    table_set_rust_fn_static(state, table, "SetHitTestTargetAndSendPing", select_and_send)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPingWorldHit", supply_hit)
}

fn supply_hit(state: &mut LuaState) -> LuaResult<u32> {
    let cursor = read_cursor_position(state)?;
    let guid = Option::<String>::from_stack(state, 3)?;
    if !cursor.0.is_finite() || !cursor.1.is_finite() {
        return Err(runtime_error("expected finite cursor coordinates"));
    }
    let mut sim = borrow_state_mut(state)?;
    let hits = &mut sim.ping_world_hits.0;
    hits.retain(|hit| hit.cursor != cursor);
    if let Some(guid) = guid.filter(|guid| !guid.is_empty()) {
        let target = PingPendingTarget {
            target_guid: guid,
            ..Default::default()
        };
        hits.push(WorldHit { cursor, target });
    }
    Ok(0)
}

fn select_world_hit(state: &mut LuaState, cursor: (f32, f32)) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let target = sim
        .ping_world_hits
        .0
        .iter()
        .find(|hit| hit.cursor == cursor)
        .map(|hit| hit.target.clone());
    let selected = target.is_some();
    sim.ping_pending = target.unwrap_or_default();
    Ok(selected)
}

fn select_target(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let cursor = read_cursor_position(state)?;
    let force_point = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    let selected = if force_point {
        borrow_state_mut(state)?.ping_pending = PingPendingTarget::default();
        false
    } else {
        select_world_hit(state, cursor)?
    };
    state.push(Val::Num(if selected { TARGET_OK } else { TARGET_FAILED }));
    Ok(1)
}

fn select_and_send(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let cursor = {
        let sim = borrow_state(state)?;
        sim.mouse_position.map(|(x, y)| (x, sim.screen_height - y))
    };
    if let Some(cursor) = cursor {
        if select_world_hit(state, cursor)? {
            return send_hit_test_ping(state);
        }
    }
    push_result(state, SendResult::failed(FAILED_GENERIC))
}
