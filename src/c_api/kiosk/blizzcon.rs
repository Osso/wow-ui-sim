//! Forever 70707 BlizzCon2026Documentation.lua:11–37, 75–85.
use super::*;
use crate::lua_bridge::FromStack;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Session {
    active: bool,
    experience: u32,
    cold_swap: bool,
    session_active: Option<bool>,
}

pub(super) fn register(state: &mut LuaState, kiosk: GcRef<Table>) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_BlizzCon2026")?;
    table_set_rust_fn_static(state, ns, "IsActive", is_active)?;
    table_set_rust_fn_static(state, ns, "GetExperience", get_experience)?;
    table_set_rust_fn_static(state, ns, "SetExperience", set_experience)?;
    table_set_rust_fn_static(state, ns, "IsColdSwapFeatureEnabled", cold_swap)?;
    table_set_rust_fn_static(state, kiosk, "IsSessionActive", session_active)?;
    register_enum(state)
}

fn register_enum(state: &mut LuaState) -> LuaResult<()> {
    use crate::c_api::helpers::{
        ensure_enum_table, ensure_paired_table_field, set_namespace_member,
    };
    let enums = ensure_enum_table(state);
    let values = ensure_paired_table_field(state, enums, "Bc26Experience")?;
    set_namespace_member(state, values, "Skyborne", Val::Num(0.0))?;
    set_namespace_member(state, values, "Dungeon", Val::Num(1.0))
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetBlizzCon2026Session", set_session)
}

fn set_session(state: &mut LuaState) -> LuaResult<u32> {
    let experience = read_experience(state, 2)?;
    let session = Session {
        active: bool::from_stack(state, 1)?,
        experience,
        cold_swap: bool::from_stack(state, 3)?,
        session_active: Some(bool::from_stack(state, 4)?),
    };
    borrow_state_mut(state)?.kiosk_session.blizzcon = session;
    Ok(0)
}

fn read_experience(state: &LuaState, index: usize) -> LuaResult<u32> {
    let experience = u32::from_stack(state, index)?;
    if experience > 1 {
        return Err(runtime_error("expected a Bc26Experience"));
    }
    Ok(experience)
}

/// The kiosk start screen (`Glue.lua:177`) selects the experience that `GetExperience` reads.
fn set_experience(state: &mut LuaState) -> LuaResult<u32> {
    let experience = read_experience(state, 1)?;
    borrow_state_mut(state)?.kiosk_session.blizzcon.experience = experience;
    Ok(0)
}

fn is_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.kiosk_session.blizzcon.active;
    state.push(Val::Bool(active));
    Ok(1)
}

fn get_experience(state: &mut LuaState) -> LuaResult<u32> {
    let experience = borrow_state(state)?.kiosk_session.blizzcon.experience;
    state.push(Val::Num(f64::from(experience)));
    Ok(1)
}

fn cold_swap(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let session = &sim.kiosk_session.blizzcon;
    let enabled = session.active && session.cold_swap;
    drop(sim);
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn session_active(state: &mut LuaState) -> LuaResult<u32> {
    let Some(active) = borrow_state(state)?.kiosk_session.blizzcon.session_active else {
        return Ok(0);
    };
    state.push(Val::Bool(active));
    Ok(1)
}
