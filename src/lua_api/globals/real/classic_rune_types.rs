//! Rune kinds of the Wrath and Mists clients: 1 Blood, 2 Unholy, 3 Frost.
//!
//! Consumers: Wrath `RuneFrame.lua:71`, Mists `RuneFrame_Shared.lua:58`.

use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// INFERRED: slots 1-2 Blood, 3-4 Unholy, 5-6 Frost. Death runes (4) are not modeled.
const RUNE_TYPES: [u8; 6] = [1, 1, 2, 2, 3, 3];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetRuneType", rune_type)
}

fn rune_type(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let index = usize::try_from(slot)
        .ok()
        .and_then(|slot| slot.checked_sub(1));
    let kind = index.and_then(|index| RUNE_TYPES.get(index));
    state.push(kind.map_or(Val::Nil, |kind| Val::Num(f64::from(*kind))));
    Ok(1)
}
