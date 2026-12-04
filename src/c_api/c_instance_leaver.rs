//! Mythic+ leaver flag. Retail 70783 and Forever 70707
//! `InstanceLeaverInfoDocumentation.lua:11–17,25–32`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::state::LuaState};

fn applies() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if applies() {
        let ns = super::ensure_namespace(state, "C_InstanceLeaver")?;
        table_set_rust_fn_static(state, ns, "IsPlayerLeaver", is_player_leaver)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if applies() {
        return builder
            .set_function("SetMythicPlusLeaver", set_player_leaver)?
            .set_function("SetLeaverWarningTimeLeft", supply_warning_time);
    }
    Ok(builder)
}

fn is_player_leaver(state: &mut LuaState) -> LuaResult<u32> {
    let flagged = borrow_state(state)?.mythic_plus_leaver;
    state.push(Val::Bool(flagged));
    Ok(1)
}

fn set_player_leaver(state: &mut LuaState) -> LuaResult<u32> {
    let flagged = bool::from_stack(state, 1)?;
    let previous = std::mem::replace(&mut borrow_state_mut(state)?.mythic_plus_leaver, flagged);
    // INFERRED: a host-supplied change dispatches the documented status event.
    if previous != flagged {
        fire_named_event_state(
            state,
            "INSTANCE_LEAVER_STATUS_CHANGED",
            &[Val::Bool(flagged)],
        );
    }
    Ok(0)
}

// INFERRED: the host observes a remaining duration or an explicit timer end.
fn supply_warning_time(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = f64::from_stack(state, 1)?;
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(rilua::runtime_error(
            "leaver warning duration must be finite and nonnegative",
        ));
    }
    let event = if seconds > 0.0 {
        "CHALLENGE_MODE_LEAVER_TIMER_STARTED"
    } else {
        "CHALLENGE_MODE_LEAVER_TIMER_ENDED"
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        sim.mythic_plus.leaver_warning_deadline = (seconds > 0.0).then_some(now + seconds);
    }
    fire_named_event_state(state, event, &[]);
    Ok(0)
}
