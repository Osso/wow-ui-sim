//! Scenario Finder eligibility supplied by the environment.

use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // LFGInfoDocumentation.lua:76 (Retail), :51 (Mists).
    table_set_rust_fn_static(
        state,
        namespace,
        "CanPlayerUseScenarioFinder",
        can_player_use_scenario_finder,
    )
}

fn can_player_use_scenario_finder(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = borrow_state(state)?.scenario_finder_availability.clone();
    let (can_use, failure_reason) = supplied.unwrap_or_else(|| {
        use crate::client_profile::{ACTIVE, ClientProfile};
        // INFERRED: retain the Mists scenario default and require Retail service input.
        (ACTIVE == ClientProfile::Mists, String::new())
    });
    let reason = create_string(state, &failure_reason);
    state.push(Val::Bool(can_use));
    state.push(reason);
    Ok(2)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::{FromStack, stack_val};
    let Val::Bool(allowed) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetScenarioFinderAvailability: expected a Boolean",
        ));
    };
    let reason = String::from_stack(state, 2)?;
    crate::lua_api::methods::borrow_state_mut(state)?.scenario_finder_availability =
        Some((allowed, reason));
    Ok(0)
}
