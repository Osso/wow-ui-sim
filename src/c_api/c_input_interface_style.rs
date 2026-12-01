//! PTR and Forever input style backed by the shared environment-local input state.
//! Keyboard/mouse is existing simulator policy, not a documented native default.
use crate::event::{Event, EventArg};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputInterfaceStyle {
    #[default]
    Mkb = 0,
    Gamepad = 1,
}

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

impl SimState {
    /// Queue the source-documented new/old payload after updating model state.
    /// Re-selecting the current style is a simulator no-transition policy.
    pub fn set_input_interface_style(&mut self, style: InputInterfaceStyle) {
        if let Some(old) = self.replace_input_interface_style(style) {
            self.events.push(Event {
                name: "INPUT_DEVICE_INTERFACE_TRANSITION".to_owned(),
                args: vec![
                    EventArg::Number(style as u8 as f64),
                    EventArg::Number(old as u8 as f64),
                ],
            });
        }
    }

    pub(crate) fn replace_input_interface_style(
        &mut self,
        style: InputInterfaceStyle,
    ) -> Option<InputInterfaceStyle> {
        let old = std::mem::replace(&mut self.input_interface_style, style);
        (old != style).then_some(old)
    }
}
