//! `C_InstanceEncounter` state-backed encounter probes.

use crate::c_api::ensure_namespace;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::c_instance_encounter::is_encounter_in_progress;

pub fn register_c_instance_encounter_surface(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.ships_api_documentation() {
        return Ok(());
    }

    let namespace = ensure_namespace(state, "C_InstanceEncounter")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsEncounterInProgress",
        is_encounter_in_progress,
    )?;
    table_set_rust_fn_static(state, namespace, "IsEncounterLimitingResurrections", |s| {
        let value = borrow_state(s)?.encounter_policy.limiting_resurrections;
        s.push(Val::Bool(value));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, namespace, "IsEncounterSuppressingRelease", |s| {
        let value = borrow_state(s)?.encounter_policy.suppressing_release;
        s.push(Val::Bool(value));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, namespace, "ShouldShowTimelineForEncounter", |s| {
        let value = borrow_state(s)?.encounter_policy.show_timeline;
        s.push(Val::Bool(value));
        Ok(1)
    })
}
