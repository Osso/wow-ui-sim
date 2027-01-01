//! The gain modifiers of the pet tooltips. The server decides them and no other model computes them,
//! so the host supplies them.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::collections::HashMap;

/// The factor of a unit without a supplied one. INFERRED on the Classic clients: 1, the unscaled
/// gain, because the pet tooltips multiply by it (Wrath `PetPaperDollFrame.lua:588-594`,
/// `TBC/PetPaperDollFrame.lua:177-183`, `Cata/PaperDollFrame.lua:847-853`).
const DEFAULT_MODIFIER: f64 = if cfg!(modern_retail_api) { 0.0 } else { 1.0 };

#[derive(Debug, Default)]
pub(crate) struct UnitServerValues {
    /// Unit token to its health and power factors.
    modifiers: HashMap<String, (f64, f64)>,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail and Forever UnitDocumentation.lua:183,320.
    LuaApiMut::register_function(lua, "GetUnitHealthModifier", health_modifier)?;
    LuaApiMut::register_function(lua, "GetUnitPowerModifier", power_modifier)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetUnitModifiers", set_modifiers)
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

/// `A_Admin.SetUnitModifiers(unit, health, power)`.
fn set_modifiers(state: &mut LuaState) -> LuaResult<u32> {
    let (unit, health, power) = <(String, f64, f64)>::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let modifiers = &mut sim.unit_server_values.modifiers;
    modifiers.insert(unit, (health, power));
    Ok(0)
}
