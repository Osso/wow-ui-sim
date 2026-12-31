//! The tier talent globals that the modern clients keep (clean-room 549). The simulator has no
//! legacy talent records here: every tier is closed and no point is free.
//! Contract: `docs/specs/retail-legacy-talent-query.md`.

use super::number_argument::truncated_integer;
use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_integer};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

/// The number of tiers with an unlock level.
const TIERS: i32 = 7;
const INVALID_GROUP: &str = "Invalid specGroupIndex parameter! Usage: GetTalentInfo(tier, column, specGroupIndex [, isInspect, inspectUnit])";

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumUnspentTalents", |state| {
        state.push(Val::Num(0.0));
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
