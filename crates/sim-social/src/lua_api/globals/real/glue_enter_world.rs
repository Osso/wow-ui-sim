//! R74 EnterWorld: resolve and copy the selected record without reading arguments.
//! Glue-only publication and zero returns are approved policy based on INFERRED
//! evidence. Dispatch is deferred to the host; native lifecycle remains UNKNOWN.

use crate::c_api::c_login::character_roster::slots_for_sim;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if borrow_state(state)?.screen_kind.is_glue() {
        table_set_rust_fn_static(state, state.global, "EnterWorld", enter_world)
    } else {
        table_set(state, Val::Table(state.global), "EnterWorld", Val::Nil);
        Ok(())
    }
}

fn enter_world(state: &mut LuaState) -> LuaResult<u32> {
    let record = {
        let sim = borrow_state(state)?;
        let slots = slots_for_sim(&sim);
        usize::try_from(sim.glue_login.selected_character_index)
            .ok()
            .and_then(|index| slots.get(index))
            .and_then(|slot| slot.resolved_record())
            .cloned()
    };
    if let Some(record) = record {
        // One owned snapshot per valid call is host queueing policy, not a claim
        // about native request cadence. Never bootstrap Game in this callback.
        borrow_state_mut(state)?
            .glue_login
            .queue_world_entry_request(record);
    }
    Ok(0)
}
