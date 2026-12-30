//! Shared commentator state used by the original UI consumers.

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

mod directories;
mod history;
mod match_readings;
mod spectator_calls;

#[derive(Debug, Default)]
pub(crate) struct CommentatorMatch {
    history: history::History,
    readings: match_readings::MatchReadings,
    teams_swapped: bool,
}

fn publish(state: &mut LuaState, row: &serde_json::Value) -> LuaResult<u32> {
    let value = super::helpers::allocate_lua_value_from_json(state, row);
    state.push(value);
    Ok(1)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // CommentatorFrameDocumentation.lua: Forever 70707 :1426, Mists :1261.
    let mouse_disabled_profile = ACTIVE.ships_api_documentation();
    let spectating_profile = ACTIVE.shares_retail_12_api();
    if !mouse_disabled_profile && !spectating_profile {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_Commentator")?;
    if mouse_disabled_profile {
        table_set_rust_fn_static(state, namespace, "SetMouseDisabled", set_mouse_disabled)?;
    }
    if spectating_profile {
        table_set_rust_fn_static(state, namespace, "IsSpectating", is_spectating)?;
        history::register(state, namespace)?;
        match_readings::register(state, namespace)?;
        directories::register(state)?;
        spectator_calls::register(state)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
        builder
            .set_function("SetSpectating", set_spectating)?
            .set_function("SetCommentatorMatch", match_readings::supply)
    } else {
        Ok(builder)
    }
}

// INFERRED R88ek (native evidence pending): reuse the supplied simulator scenario.
fn is_spectating(state: &mut LuaState) -> LuaResult<u32> {
    let spectating = borrow_state(state)?.spectating;
    state.push(Val::Bool(spectating));
    Ok(1)
}

fn set_spectating(state: &mut LuaState) -> LuaResult<u32> {
    let spectating = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.spectating = spectating;
    Ok(0)
}

fn set_mouse_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let disabled = match value {
        Val::Nil => {
            return Err(runtime_error(
                "Usage: C_Commentator.SetMouseDisabled(disabled)",
            ));
        }
        Val::Bool(false) => false,
        _ => true,
    };
    let requested = {
        let mut sim = borrow_state_mut(state)?;
        sim.mouse_disabled = Some(disabled);
        let available = sim.mouse_force_available
            || (!disabled
                && sim.mouse_availability_source
                && (!sim.mouse_availability_inhibited || sim.mouse_inhibition_cancelled));
        let changed = sim.mouse_available != Some(available);
        sim.mouse_available = Some(available);
        if !changed {
            None
        } else if available {
            sim.mouse_available_cursor_requested
        } else {
            Some(false)
        }
    };
    if let Some(visible) = requested {
        crate::lua_api::globals::real::mouse_probes::set_cursor_visibility(state, visible)?;
    }
    Ok(0)
}
