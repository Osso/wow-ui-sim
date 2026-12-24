//! Host-supplied unit status and modifier observations.
//! These values are not derived from native scaling or race-unlock policy.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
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
    #[cfg(modern_retail_api)]
    health_modifier: f64,
    #[cfg(modern_retail_api)]
    power_modifier: f64,
    #[cfg(modern_retail_api)]
    allied_race: bool,
    #[cfg(modern_retail_api)]
    heritage_armor_unlocked: bool,
    show_name: Option<bool>,
    widget_set: Option<u32>,
    widgets_only: bool,
    pvp_classification: Option<u32>,
    #[cfg(modern_retail_api)]
    mercenary: bool,
    pvp_sanctuary: bool,
    #[cfg(modern_retail_api)]
    chromie_time_id: u32,
    #[cfg(modern_retail_api)]
    in_party_shard: bool,
    #[cfg(feature = "retail-12-1-5")]
    quest_trivial_range: Option<u32>,
    #[cfg(feature = "retail-12-1-5")]
    scaling_quest_trivial_range: Option<u32>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
impl UnitObservations {
    pub(crate) fn player_chromie_time_id(&self) -> u32 {
        self.units
            .get("player")
            .map_or(0, |row| row.chromie_time_id)
    }
}

const PRESENTATION_AND_PHASE_QUERIES: &[(&str, RustFn)] = &[
    ("UnitNameplateShowsWidgetsOnly", widgets_only),
    ("UnitShouldDisplayName", should_display_name),
    ("UnitWidgetSet", widget_set),
    ("UnitPvpClassification", pvp_classification),
    #[cfg(modern_retail_api)]
    ("UnitIsMercenary", is_mercenary),
    ("UnitIsPVPSanctuary", is_pvp_sanctuary),
    #[cfg(modern_retail_api)]
    ("UnitChromieTimeID", chromie_time_id),
    #[cfg(modern_retail_api)]
    ("UnitInPartyShard", in_party_shard),
    #[cfg(feature = "retail-12-1-5")]
    ("UnitQuestTrivialLevelRange", quest_trivial_range),
    #[cfg(feature = "retail-12-1-5")]
    ("UnitQuestTrivialLevelRangeScaling", scaling_trivial_range),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail UnitDocumentation.lua:2291; Forever:2380.
    LuaApiMut::register_function(lua, "UnitIsTrivial", is_trivial)?;
    // Retail UnitDocumentation.lua:2466; Forever:2555.
    LuaApiMut::register_function(lua, "UnitNumPowerBarTimers", power_bar_timers)?;
    #[cfg(modern_retail_api)]
    register_modern_queries(lua)?;
    for &(name, handler) in PRESENTATION_AND_PHASE_QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

/// The Classic clients have no allied races and register their own unit modifiers.
#[cfg(modern_retail_api)]
fn register_modern_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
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

#[cfg(modern_retail_api)]
fn health_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(row.health_modifier));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn power_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(row.power_modifier));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn allied_race_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.allied_race));
    state.push(Val::Bool(row.heritage_armor_unlocked));
    Ok(2)
}

fn widgets_only(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.widgets_only && row.widget_set.is_some()));
    Ok(1)
}

fn should_display_name(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let row = read_unit(state)?;
    let show = match row.show_name {
        Some(show) => show,
        None => crate::lua_api::globals::group_queries::unit_exists_in_state(
            &*borrow_state(state)?,
            &unit,
        ),
    };
    state.push(Val::Bool(show));
    Ok(1)
}

fn widget_set(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = read_unit(state)?.widget_set else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn pvp_classification(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_unit(state)?.pvp_classification;
    state.push(value.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn is_mercenary(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.mercenary));
    Ok(1)
}

fn is_pvp_sanctuary(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_else(|| "player".into());
    let sanctuary = borrow_state(state)?
        .unit_observations
        .units
        .get(&unit)
        .is_some_and(|row| row.pvp_sanctuary);
    state.push(Val::Bool(sanctuary));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn chromie_time_id(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Num(f64::from(row.chromie_time_id)));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn in_party_shard(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    state.push(Val::Bool(row.in_party_shard));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn quest_trivial_range(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    push_quest_range(state, row.quest_trivial_range)
}

#[cfg(feature = "retail-12-1-5")]
fn scaling_trivial_range(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_unit(state)?;
    push_quest_range(state, row.scaling_quest_trivial_range)
}

// Best guess when no server-specific level band is provided: retain the classic
// green-range baseline, with the per-unit threshold independently overridable.
#[cfg(feature = "retail-12-1-5")]
fn push_quest_range(state: &mut LuaState, supplied: Option<u32>) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let level = {
        let sim = borrow_state(state)?;
        crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(&sim, &unit)
            .map(|unit| unit.level)
    };
    let range = supplied
        .or_else(|| level.map(crate::lua_api::globals::quest_surface::legacy_quest_green_range))
        .unwrap_or_default();
    state.push(Val::Num(f64::from(range)));
    Ok(1)
}

#[cfg(all(test, modern_retail_api))]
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
