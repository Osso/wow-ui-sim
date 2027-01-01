//! The deserter and random dungeon cooldowns of the dungeon finder.
//!
//! INFERRED (R88h127): the player has an absolute `GetTime` deadline, nil when inactive. The
//! cooldown of a group member is an aura without a deadline.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::globals::unit_misc::read_existing_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::HashSet;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGDeserterExpiration", |state| {
        push_deadline(state, |sim| sim.lfd_deserter_expiration)
    })?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetLFGDeserterExpiration", |state| {
            set_deadline(state, |sim| &mut sim.lfd_deserter_expiration)
        })?
        .set_function("SetLFGRandomCooldownExpiration", |state| {
            set_deadline(state, |sim| &mut sim.lfd_random_cooldown_expiration)
        })?
        .set_function("SetUnitLFGCooldown", set_unit_cooldown)
}

pub(crate) fn get_random_cooldown_expiration(state: &mut LuaState) -> LuaResult<u32> {
    push_deadline(state, |sim| sim.lfd_random_cooldown_expiration)
}

pub(crate) fn unit_has_deserter(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_cooldown(
        state,
        |sim| sim.lfd_deserter_expiration,
        |sim| &sim.lfg_deserter_units,
    )
}

pub(crate) fn unit_has_random_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_cooldown(
        state,
        |sim| sim.lfd_random_cooldown_expiration,
        |sim| &sim.lfg_random_cooldown_units,
    )
}

fn active(sim: &SimState, deadline: Option<f64>) -> Option<f64> {
    deadline.filter(|deadline| *deadline > sim.clock_elapsed().as_secs_f64())
}

fn push_deadline(
    state: &mut LuaState,
    deadline: impl Fn(&SimState) -> Option<f64>,
) -> LuaResult<u32> {
    let expiration = {
        let sim = borrow_state(state)?;
        active(&sim, deadline(&sim))
    };
    state.push(expiration.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn push_unit_cooldown(
    state: &mut LuaState,
    deadline: impl Fn(&SimState) -> Option<f64>,
    units: impl Fn(&SimState) -> &HashSet<String>,
) -> LuaResult<u32> {
    let unit = read_existing_unit(state)?;
    let has_cooldown = {
        let sim = borrow_state(state)?;
        unit.is_some_and(|unit| match canonical_unit(&sim, &unit) {
            "player" => active(&sim, deadline(&sim)).is_some(),
            member => units(&sim).contains(member),
        })
    };
    state.push(Val::Bool(has_cooldown));
    Ok(1)
}

fn set_deadline(
    state: &mut LuaState,
    field: impl Fn(&mut SimState) -> &mut Option<f64>,
) -> LuaResult<u32> {
    let expiration = Option::<f64>::from_stack(state, 1)?;
    if expiration.is_some_and(|deadline| !deadline.is_finite() || deadline < 0.0) {
        return Err(runtime_error("the dungeon finder deadline is invalid"));
    }
    *field(&mut *borrow_state_mut(state)?) = expiration;
    dispatch_event_now(state, "LFG_COOLDOWNS_UPDATED", &[])?;
    Ok(0)
}

/// `A_Admin.SetUnitLFGCooldown(unit, kind, active)` for a group member.
fn set_unit_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let kind = String::from_stack(state, 2)?;
    let is_active = bool::from_stack(state, 3)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let units = match kind.as_str() {
            "deserter" => &mut sim.lfg_deserter_units,
            "random" => &mut sim.lfg_random_cooldown_units,
            other => return Err(runtime_error(format!("unknown cooldown: {other}"))),
        };
        if is_active {
            units.insert(unit);
        } else {
            units.remove(&unit);
        }
    }
    dispatch_event_now(state, "LFG_COOLDOWNS_UPDATED", &[])?;
    Ok(0)
}
