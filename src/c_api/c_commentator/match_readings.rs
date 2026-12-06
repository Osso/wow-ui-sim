//! Host-supplied current match observations.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MatchReadings {
    team_names: Vec<String>,
    dampening_percent: f64,
    unit_colors: HashMap<String, [f64; 4]>,
    crowd_control: HashMap<String, CrowdControl>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CrowdControl {
    spell_id: u32,
    expiration: f64,
    duration: f64,
}

pub(super) fn register(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "FindTeamNameInCurrentInstance",
            find_team_name as rilua::RustFn,
        ),
        ("GetDampeningPercent", get_dampening),
        ("GetTeamColorByUnit", get_unit_color),
        ("GetPlayerCrowdControlInfoByUnit", get_crowd_control),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let readings = serde_json::from_str(&json).map_err(|error| runtime_error(error.to_string()))?;
    borrow_state_mut(state)?.commentator_match.readings = readings;
    Ok(0)
}

fn find_team_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let name = {
        let sim = borrow_state(state)?;
        index.checked_sub(1).and_then(|index| {
            sim.commentator_match
                .readings
                .team_names
                .get(index)
                .cloned()
        })
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn get_dampening(state: &mut LuaState) -> LuaResult<u32> {
    let percent = borrow_state(state)?
        .commentator_match
        .readings
        .dampening_percent;
    state.push(Val::Num(percent));
    Ok(1)
}

fn get_unit_color(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let color = borrow_state(state)?
        .commentator_match
        .readings
        .unit_colors
        .get(&unit)
        .copied();
    // R88h180: Forever 1.60.1.70707 zeroes color data on a miss.
    let color = match color {
        Some(color) => color,
        None if crate::client_profile::ACTIVE
            == crate::client_profile::ClientProfile::WowForever =>
        {
            [0.0; 4]
        }
        None => return Err(runtime_error("commentator unit color not supplied")),
    };
    let factory = crate::c_api::global_val(state, "CreateColor");
    let value = call_function_state(state, factory, &color.map(Val::Num))?;
    state.push(value);
    Ok(1)
}

fn get_crowd_control(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let cc = {
        let sim = borrow_state(state)?;
        // R88h180 (70707): the cached Forever contract requires active commentary.
        // Use the existing supplied spectating state; native miss arity is unknown.
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
            && !sim.spectating
        {
            return Ok(0);
        }
        sim.commentator_match
            .readings
            .crowd_control
            .get(&unit)
            .copied()
    };
    let Some(cc) = cc else { return Ok(0) };
    state.push(Val::Num(f64::from(cc.spell_id)));
    state.push(Val::Num(cc.expiration));
    state.push(Val::Num(cc.duration));
    Ok(3)
}
