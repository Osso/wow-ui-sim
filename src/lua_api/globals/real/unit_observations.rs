//! Host-supplied unit status and modifier observations.
//! These values are not derived from native scaling or race-unlock policy.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UnitObservations {
    units: BTreeMap<String, UnitReading>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct UnitReading {
    trivial: bool,
    power_bar_timers: u32,
    health_modifier: f64,
    power_modifier: f64,
    allied_race: bool,
    heritage_armor_unlocked: bool,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail UnitDocumentation.lua:2291; Forever:2380.
    LuaApiMut::register_function(lua, "UnitIsTrivial", is_trivial)?;
    // Retail UnitDocumentation.lua:2466; Forever:2555.
    LuaApiMut::register_function(lua, "UnitNumPowerBarTimers", power_bar_timers)?;
    // Retail and Forever UnitDocumentation.lua:183,320.
    LuaApiMut::register_function(lua, "GetUnitHealthModifier", health_modifier)?;
    LuaApiMut::register_function(lua, "GetUnitPowerModifier", power_modifier)?;
    // Retail UnitDocumentation.lua:619; Forever:629.
    LuaApiMut::register_function(lua, "UnitAlliedRaceInfo", allied_race_info)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetUnitObservations", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid unit observation: {error}")))?;
    borrow_state_mut(state)?.unit_observations = observation;
    Ok(0)
}

fn read_unit(state: &mut LuaState) -> LuaResult<UnitReading> {
    let key = String::from_stack(state, 1)?;
    Ok(borrow_state(state)?
        .unit_observations
        .units
        .get(&key)
        .cloned()
        .unwrap_or_default())
}

fn is_trivial(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.trivial));
    Ok(1)
}

fn power_bar_timers(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(f64::from(row.power_bar_timers)));
    Ok(1)
}

fn health_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(row.health_modifier));
    Ok(1)
}

fn power_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(row.power_modifier));
    Ok(1)
}

fn allied_race_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.allied_race));
    state.push(Val::Bool(row.heritage_armor_unlocked));
    Ok(2)
}

#[cfg(test)]
#[test]
fn unit_observations_distinguish_unit_tokens_and_clear() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetUnitObservations('{"units":{"player":{"trivial":false,"powerBarTimers":1,"healthModifier":1.25,"powerModifier":0.75,"alliedRace":true,"heritageArmorUnlocked":false},"target":{"trivial":true,"powerBarTimers":3,"healthModifier":0.5,"powerModifier":1.5,"alliedRace":true,"heritageArmorUnlocked":true}}}')
        assert(not UnitIsTrivial('player') and UnitIsTrivial('target'))
        assert(UnitNumPowerBarTimers('player') == 1 and UnitNumPowerBarTimers('target') == 3)
        assert(GetUnitHealthModifier('player') == 1.25 and GetUnitHealthModifier('target') == 0.5)
        assert(GetUnitPowerModifier('player') == 0.75 and GetUnitPowerModifier('target') == 1.5)
        local allied,heritage = UnitAlliedRaceInfo('player')
        assert(allied and not heritage)
        allied,heritage = UnitAlliedRaceInfo('target')
        assert(allied and heritage)
        A_Admin.SetUnitObservations('{}')
        assert(not UnitIsTrivial('target') and UnitNumPowerBarTimers('target') == 0)
        assert(GetUnitHealthModifier('player') == 0 and GetUnitPowerModifier('player') == 0)
        allied,heritage = UnitAlliedRaceInfo('target')
        assert(not allied and not heritage)
    "#).unwrap();
}
