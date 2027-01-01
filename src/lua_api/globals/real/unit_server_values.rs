//! Values of a unit that the server decides and that no other model computes: the gain modifiers of
//! the pet tooltips and the membership in another group. The host supplies them.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::collections::{HashMap, HashSet};

/// The factor of a unit without a supplied one. INFERRED on the Classic clients: 1, the unscaled
/// gain, because the pet tooltips multiply by it (Wrath `PetPaperDollFrame.lua:588-594`,
/// `TBC/PetPaperDollFrame.lua:177-183`, `Cata/PaperDollFrame.lua:847-853`).
const DEFAULT_MODIFIER: f64 = if cfg!(modern_retail_api) { 0.0 } else { 1.0 };

#[derive(Debug, Default)]
pub(crate) struct UnitServerValues {
    /// Unit token to its health and power factors.
    modifiers: HashMap<String, (f64, f64)>,
    in_other_party: HashSet<String>,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail and Forever UnitDocumentation.lua:183,320.
    LuaApiMut::register_function(lua, "GetUnitHealthModifier", health_modifier)?;
    LuaApiMut::register_function(lua, "GetUnitPowerModifier", power_modifier)?;
    LuaApiMut::register_function(lua, "UnitInOtherParty", in_other_party)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetUnitModifiers", set_modifiers)?
        .set_function("SetUnitInOtherParty", set_in_other_party)
}

fn health_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier(state, |(health, _)| health)
}

fn power_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier(state, |(_, power)| power)
}

fn push_modifier(state: &mut LuaState, pick: fn((f64, f64)) -> f64) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let supplied = borrow_state(state)?
        .unit_server_values
        .modifiers
        .get(&unit)
        .copied();
    state.push(Val::Num(supplied.map_or(DEFAULT_MODIFIER, pick)));
    Ok(1)
}

/// `UnitInOtherParty(unit)`: the unit cannot see the party chat of the player because it is in an
/// instance group (VERIFIED, clean-room 670, Retail and Forever). The group model has only the
/// instance group of the player, so the host supplies the answer.
fn in_other_party(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let elsewhere = {
        let sim = borrow_state(state)?;
        unit.is_some_and(|unit| sim.unit_server_values.in_other_party.contains(&unit))
    };
    state.push(Val::Bool(elsewhere));
    Ok(1)
}

/// `A_Admin.SetUnitModifiers(unit, health, power)`.
fn set_modifiers(state: &mut LuaState) -> LuaResult<u32> {
    let (unit, health, power) = <(String, f64, f64)>::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let modifiers = &mut sim.unit_server_values.modifiers;
    modifiers.insert(unit, (health, power));
    Ok(0)
}

/// `A_Admin.SetUnitInOtherParty(unit, inOtherParty)`. A change sends `UNIT_OTHER_PARTY_CHANGED`.
fn set_in_other_party(state: &mut LuaState) -> LuaResult<u32> {
    let (unit, elsewhere) = <(String, bool)>::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let units = &mut sim.unit_server_values.in_other_party;
        if elsewhere {
            units.insert(unit.clone())
        } else {
            units.remove(&unit)
        }
    };
    if changed {
        let unit = create_string(state, &unit);
        dispatch_event_now(state, "UNIT_OTHER_PARTY_CHANGED", &[unit])?;
    }
    Ok(0)
}
