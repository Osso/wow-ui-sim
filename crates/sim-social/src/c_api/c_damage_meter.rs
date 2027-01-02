use super::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_damage_meter::DamageMeterAvailableCombatSession;
pub use sim_base::c_api::c_damage_meter::DamageMeterCombatSession;
pub use sim_base::c_api::c_damage_meter::DamageMeterCombatSessionSource;
pub use sim_base::c_api::c_damage_meter::DamageMeterCombatSource;
pub use sim_base::c_api::c_damage_meter::DamageMeterCombatSpell;
pub use sim_base::c_api::c_damage_meter::DamageMeterCombatSpellUnitDetails;
pub use sim_base::c_api::c_damage_meter::DamageMeterSourceKey;
use sim_base::c_api::player_conditions::requires_level_10;

mod snapshot;

const CURRENT_SESSION_TYPE: i32 = 1;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_DamageMeter")?;
    let functions: &[(&str, rilua::RustFn)] = &[
        ("IsDamageMeterAvailable", is_available),
        ("GetAvailableCombatSessions", available_sessions),
        ("GetCurrentCombatSessionID", current_session_id),
        ("GetCombatSessionFromID", session_from_id),
        ("GetCombatSessionFromType", session_from_type),
        ("GetCombatSessionSourceFromID", source_from_id),
        ("GetCombatSessionSourceFromType", source_from_type),
        ("GetSessionDurationSeconds", duration_seconds),
        ("ResetAllCombatSessions", reset_sessions),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// The supplied answer, else the player condition set 36 of Retail and PTR. Forever has no such set, and its native
/// answer is not known.
fn availability(sim: &SimState) -> (bool, String) {
    if let Some(available) = sim.damage_meter.available {
        return (available, sim.damage_meter.failure_reason.clone());
    }
    let (available, reason) = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => requires_level_10(sim),
        _ => (false, ""),
    };
    (available, reason.to_owned())
}

fn is_available(state: &mut LuaState) -> LuaResult<u32> {
    let (available, reason) = availability(&*borrow_state(state)?);
    state.push(Val::Bool(available));
    let reason = create_string(state, &reason);
    state.push(reason);
    Ok(2)
}

fn available_sessions(state: &mut LuaState) -> LuaResult<u32> {
    let entries = borrow_state(state)?.damage_meter.available_sessions.clone();
    snapshot::push_available_sessions(state, &entries);
    Ok(1)
}

fn current_session_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .damage_meter
        .bound_session_id(CURRENT_SESSION_TYPE);
    state.push(id.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

fn duration_seconds(state: &mut LuaState) -> LuaResult<u32> {
    let session_type = i32::from_stack(state, 1)?;
    let duration = {
        let sim = borrow_state(state)?;
        let input = &sim.damage_meter;
        let id = input.bound_session_id(session_type);
        input
            .available_sessions
            .iter()
            .find(|entry| Some(entry.session_id) == id)
            .and_then(|entry| entry.duration_seconds)
    };
    state.push(duration.map_or(Val::Nil, Val::Num));
    Ok(1)
}

/// No automatic documentation annotation enforcement exists in registration or
/// C_Secrets. Fail explicitly rather than disclose plain input during combat.
/// Retire this block only after field-level secrecy and selector access are modeled.
fn require_out_of_combat(state: &LuaState) -> LuaResult<()> {
    if borrow_state(state)?.player.in_combat {
        return Err(rilua::runtime_error(
            "C_DamageMeter combat publication is unavailable: field secrecy is not modeled",
        ));
    }
    Ok(())
}

fn session_from_id(state: &mut LuaState) -> LuaResult<u32> {
    require_out_of_combat(state)?;
    let id = i64::from_stack(state, 1)?;
    let meter = i32::from_stack(state, 2)?;
    push_session(state, Some(id), meter)
}

fn session_from_type(state: &mut LuaState) -> LuaResult<u32> {
    require_out_of_combat(state)?;
    let session_type = i32::from_stack(state, 1)?;
    let meter = i32::from_stack(state, 2)?;
    let id = borrow_state(state)?
        .damage_meter
        .bound_session_id(session_type);
    push_session(state, id, meter)
}

fn push_session(state: &mut LuaState, id: Option<i64>, meter: i32) -> LuaResult<u32> {
    let input = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.damage_meter.sessions.get(&(id, meter)))
            .cloned()
    };
    // Missing-selector empty wrappers are simulator policy, not stored records.
    snapshot::push_session(state, &input.unwrap_or_default());
    Ok(1)
}

fn source_from_id(state: &mut LuaState) -> LuaResult<u32> {
    require_out_of_combat(state)?;
    let id = i64::from_stack(state, 1)?;
    let meter = i32::from_stack(state, 2)?;
    let selector = DamageMeterSourceKey::from_arguments(state)?;
    push_source(state, Some(id), meter, &selector)
}

fn source_from_type(state: &mut LuaState) -> LuaResult<u32> {
    require_out_of_combat(state)?;
    let session_type = i32::from_stack(state, 1)?;
    let meter = i32::from_stack(state, 2)?;
    let selector = DamageMeterSourceKey::from_arguments(state)?;
    let id = borrow_state(state)?
        .damage_meter
        .bound_session_id(session_type);
    push_source(state, id, meter, &selector)
}

fn push_source(
    state: &mut LuaState,
    id: Option<i64>,
    meter: i32,
    selector: &DamageMeterSourceKey,
) -> LuaResult<u32> {
    let input = borrow_state(state)?
        .damage_meter
        .find_source_details(id, meter, selector)
        .cloned();
    snapshot::push_source_details(state, &input.unwrap_or_default());
    Ok(1)
}

fn reset_sessions(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.damage_meter.clear_sessions();
    Ok(0)
}
