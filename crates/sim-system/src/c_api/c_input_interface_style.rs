use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::c_api::c_input_interface_style::STYLE_CVAR;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_InputInterfaceStyle")?;
    table_set_rust_fn_static(state, namespace, "GetCurrentStyle", get_current_style)?;
    let enums = super::ensure_namespace(state, "Enum")?;
    let values =
        crate::c_api::ensure_namespace_table_field(state, enums, "InputDeviceInterfaceType")?;
    super::set_namespace_member(state, Val::Table(values), "Mkb", Val::Num(0.0))?;
    super::set_namespace_member(state, Val::Table(values), "Gamepad", Val::Num(1.0))?;
    Ok(())
}

fn get_current_style(state: &mut LuaState) -> LuaResult<u32> {
    let style = borrow_state(state)?.input_interface_style;
    state.push(Val::Num(style as u8 as f64));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub mod request {
    pub(crate) use sim_base::c_api::c_input_interface_style::request::request_style;
    pub(crate) use sim_base::c_api::c_input_interface_style::request::write_style_cvar;
}
#[cfg(feature = "client-wowforever")]
pub(crate) use request::{request_style, write_style_cvar};
