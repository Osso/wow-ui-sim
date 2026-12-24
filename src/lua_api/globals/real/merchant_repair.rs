//! INFERRED R88dx: the selected MerchantFrame consumer reads repair capability.
//! Mists, Era and Anniversary read it in `MerchantFrame.lua` too; no host opens a
//! repair merchant there yet.

use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn can_merchant_repair(state: &mut LuaState) -> LuaResult<u32> {
    let can_repair = {
        let model = borrow_state(state)?;
        model.merchant_frame_open && model.merchant_repair_capable
    };
    state.push(Val::Bool(can_repair));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CanMerchantRepair", can_merchant_repair)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    crate::c_api::merchant_repair::register(lua)?;
    Ok(())
}
