//! The stored graphics setting (normal or raid) of Retail, PTR and Forever.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn get_current_graphics_setting(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.current_graphics_setting;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

pub fn set_current_graphics_setting(state: &mut LuaState) -> LuaResult<u32> {
    let value = i32::from_stack(state, 1)?;
    if !(0..=1).contains(&value) {
        return Err(runtime_error(
            "SetCurrentGraphicsSetting: setting must be 0 or 1",
        ));
    }
    borrow_state_mut(state)?.current_graphics_setting = value;
    Ok(0)
}
