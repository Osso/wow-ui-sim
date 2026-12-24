//! Health and power modifiers of a unit on the Classic clients.
//! The pet attribute tooltips multiply the gain by them: Wrath `PetPaperDollFrame.lua:588-594`,
//! `TBC/PetPaperDollFrame.lua:177-183` and `Cata/PaperDollFrame.lua:847-853`.
//! INFERRED: 1, the unscaled gain. Retire when the pet model has the modifiers of its family.
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetUnitHealthModifier", unscaled)?;
    LuaApiMut::register_function(lua, "GetUnitPowerModifier", unscaled)?;
    Ok(())
}

fn unscaled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}
