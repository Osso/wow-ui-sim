//! The tier talent globals that the modern clients keep (clean-room 549). The simulator has no
//! legacy talent records here: every tier is closed and no point is free.
//! Contract: `docs/specs/retail-legacy-talent-query.md`.

use super::number_argument::truncated_integer;
use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_integer};
#[cfg(not(feature = "client-wowforever"))]
use crate::lua_api::methods::table_get;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
#[cfg(not(feature = "client-wowforever"))]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

/// The number of tiers with an unlock level.
const TIERS: i32 = 7;
const INVALID_GROUP: &str = "Invalid specGroupIndex parameter! Usage: GetTalentInfo(tier, column, specGroupIndex [, isInspect, inspectUnit])";

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumUnspentTalents", |state| {
        state.push(Val::Num(0.0));
        Ok(1)
    })?;
    // `GetTalentInfoBySpecialization(specIndex, tier, column)`: no record gives nil (INFERRED).
    LuaApiMut::register_function(lua, "GetTalentInfoBySpecialization", |state| {
        state.push(Val::Nil);
        Ok(1)
    })?;
    LuaApiMut::register_function(lua, "GetTalentTierInfo", get_talent_tier_info)
}

/// `GetTalentTierInfo(tier, specGroupIndex, isInspect, unit)`: available, selected column, level.
fn get_talent_tier_info(state: &mut LuaState) -> LuaResult<u32> {
    let row = usage_integer(state, "Usage: GetTalentTierInfo(tier)")?.wrapping_sub(1);
    if !bool::from_stack(state, 3)? {
        let group = coerce_number(state, stack_val(state, 2)).unwrap_or(0.0);
        match truncated_integer(group)? {
            ..=0 => return Ok(0),
            1 => {}
            _ => return Err(runtime_error(INVALID_GROUP)),
        }
    }
    let unlock_level = if row < TIERS { Val::Num(0.0) } else { Val::Nil };
    for value in [Val::Bool(false), Val::Num(0.0), unlock_level] {
        state.push(value);
    }
    Ok(3)
}

/// `C_SpecializationInfo.GetTalentInfo(query)` of Retail and PTR.
#[cfg(not(feature = "client-wowforever"))]
pub(super) fn get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let query = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(query, Val::Table(_)) {
        return Err(usage_error(
            state,
            1,
            "Usage: local result = C_SpecializationInfo.GetTalentInfo(query)",
        ));
    }
    validate_talent_index(state, query, "groupIndex")?;
    let has_tier = validate_talent_index(state, query, "tier")?;
    let has_column = validate_talent_index(state, query, "column")?;
    validate_talent_index(state, query, "specializationIndex")?;
    validate_talent_index(state, query, "talentIndex")?;
    for field in ["isInspect", "isPet"] {
        let value = table_get(state, query, field);
        rilua::table_security::unwrap_secret(state, value)?;
    }
    let target = table_get(state, query, "target");
    let target = rilua::table_security::unwrap_secret(state, target)?;
    if !matches!(target, Val::Nil | Val::Num(_) | Val::Str(_)) {
        return Err(rilua::runtime_error("query.target requires a unit token"));
    }
    if !has_tier {
        return Err(rilua::runtime_error("query.tier must be specified."));
    }
    if !has_column {
        return Err(rilua::runtime_error("query.column must be specified."));
    }
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
/// Validate a provided index and report whether the field was supplied.
fn validate_talent_index(state: &mut LuaState, query: Val, field: &str) -> LuaResult<bool> {
    let value = table_get(state, query, field);
    let value = rilua::table_security::unwrap_secret(state, value)?;
    match value {
        Val::Nil => Ok(false),
        Val::Num(number) if number.is_finite() && (0.0..=f64::from(u32::MAX)).contains(&number) => {
            Ok(true)
        }
        _ => Err(rilua::runtime_error(format!(
            "query.{field} requires an index"
        ))),
    }
}
