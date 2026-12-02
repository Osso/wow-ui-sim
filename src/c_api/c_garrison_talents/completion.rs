//! The completion pair is separate from research progress (R88h155).

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const COMPLETION_TYPE: &str = "garrisonCompleteTalentType";
const COMPLETED_TALENT: &str = "garrisonCompleteTalent";

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetCompleteTalent", read_completed_talent)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "ClearCompleteTalent",
        clear_completed_talent,
    )
}

fn read_completed_talent(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = i64::from_stack(state, 1)?;
    let talent_id = {
        let sim = borrow_state(state)?;
        let saved_type = i64::from(sim.cvars.cached_integer(COMPLETION_TYPE).unwrap_or(0));
        if garrison_type == saved_type {
            sim.cvars.cached_integer(COMPLETED_TALENT).unwrap_or(0)
        } else {
            0
        }
    };
    state.push(Val::Num(f64::from(talent_id)));
    Ok(1)
}

// The original panel acknowledges a matching completion with this call.
fn clear_completed_talent(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = i64::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let saved_type = i64::from(sim.cvars.cached_integer(COMPLETION_TYPE).unwrap_or(0));
    if garrison_type == saved_type && !sim.cvars.set(COMPLETED_TALENT, "0") {
        return Err(runtime_error("cannot clear garrison completion setting"));
    }
    Ok(0)
}
