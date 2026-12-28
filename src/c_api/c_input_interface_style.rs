//! The interface style of PTR and Forever. On Forever the CVar holds the requested style, and the
//! session start, a UI reload and the pre-world screens apply it (clean room 452). The style of PTR
//! stays 0. Spec: `docs/specs/forever-input-interface-style.md`.
use crate::cvars::CVarStorage;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub use sim_input::InputInterfaceStyle;

pub(crate) const STYLE_CVAR: &str = "InputDeviceInterfaceStyle";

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

fn parse_style(value: &str) -> Option<InputInterfaceStyle> {
    match value {
        "0" => Some(InputInterfaceStyle::Mkb),
        "1" => Some(InputInterfaceStyle::Gamepad),
        _ => None,
    }
}

/// The style that the client applies when it reads the CVar.
pub(crate) fn requested_style(cvars: &CVarStorage) -> InputInterfaceStyle {
    if !cfg!(feature = "client-wowforever") {
        return InputInterfaceStyle::Mkb;
    }
    cvars
        .get(STYLE_CVAR)
        .and_then(|value| parse_style(&value))
        .unwrap_or_default()
}

impl SimState {
    /// Apply the style of the CVar and return the old style if it changed.
    pub fn apply_requested_interface_style(&mut self) -> Option<InputInterfaceStyle> {
        let style = requested_style(&self.cvars);
        self.input_interface_style.transition_to(style)
    }
}

/// The pre-world screens apply the style at an update and send the event, without a UI reload.
pub(crate) fn apply_on_glue_screen(env: &crate::lua_api::WowLuaEnv) -> crate::Result<()> {
    let change = {
        let mut sim = env.state().borrow_mut();
        if !sim.screen_kind.is_glue() {
            return Ok(());
        }
        sim.apply_requested_interface_style()
            .map(|old| (sim.input_interface_style, old))
    };
    let Some((new, old)) = change else {
        return Ok(());
    };
    let args = [new, old].map(|style| Val::Num(f64::from(style as u8)));
    env.fire_event_with_args("INPUT_DEVICE_INTERFACE_TRANSITION", &args)
}

#[cfg(feature = "client-wowforever")]
mod request {
    use super::{InputInterfaceStyle, STYLE_CVAR, parse_style, requested_style};
    use crate::lua_api::globals::real::protected_globals::refuse_tainted_call_with;
    use crate::lua_api::globals::set_cvar_verb::write_cvar;
    use crate::lua_api::methods::{borrow_state, borrow_state_mut};
    use rilua::LuaResult;
    use rilua::vm::state::LuaState;

    /// `SetCVar` of the style. An invalid value is refused. A changed value in the world requests a
    /// UI reload. For a tainted caller a report replaces the request. The value is stored after
    /// that check in both cases (VERIFIED, clean room 452 and 455).
    pub(crate) fn write_style_cvar(state: &mut LuaState, value: &str) -> LuaResult<bool> {
        let Some(style) = parse_style(value) else {
            return Ok(false);
        };
        if is_unchanged(state, style)? {
            return Ok(true);
        }
        let in_world = borrow_state(state)?.in_world;
        if in_world && !refuse_tainted_call_with(state, "ADDON_ACTION_BLOCKED")? {
            borrow_state_mut(state)?.ui_reload_requested = true;
        }
        store_style(state, style)
    }

    /// The same change by the host, which is always a trusted caller.
    pub(crate) fn request_style(state: &mut LuaState, style: InputInterfaceStyle) -> LuaResult<()> {
        if is_unchanged(state, style)? {
            return Ok(());
        }
        let in_world = borrow_state(state)?.in_world;
        borrow_state_mut(state)?.ui_reload_requested |= in_world;
        store_style(state, style).map(drop)
    }

    /// The client compares with the old CVar value, not with the applied style.
    fn is_unchanged(state: &LuaState, style: InputInterfaceStyle) -> LuaResult<bool> {
        Ok(requested_style(&borrow_state(state)?.cvars) == style)
    }

    fn store_style(state: &mut LuaState, style: InputInterfaceStyle) -> LuaResult<bool> {
        write_cvar(state, STYLE_CVAR, &(style as u8).to_string())
    }
}
#[cfg(feature = "client-wowforever")]
pub(crate) use request::{request_style, write_style_cvar};
