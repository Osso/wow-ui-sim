//! Named color constants for Rust producers.
//!
//! Text that native code makes uses [`client_color_rgba`]: the GlobalColor row
//! of the client, so a changed Lua global has no effect. `|cnNAME:` markup still
//! uses [`global_color_rgb`]: its native lookup is UNKNOWN. A name that the
//! client does not define is nil in both.

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::table_get;
use crate::lua_api::script_helpers::collect_lua_error;
use rilua::Val;
use rilua::vm::state::LuaState;

/// `_G[name]` with Lua `__index` semantics.
pub(crate) fn global_value(state: &mut LuaState, name: &str) -> Val {
    let key = Val::Str(state.gc.intern_string(name.as_bytes()));
    let globals = Val::Table(state.global);
    match state.gettable(globals, key) {
        Ok(value) => value,
        Err(error) => {
            collect_lua_error(state, &format!("global lookup of {name} failed: {error}"));
            Val::Nil
        }
    }
}

/// RGBA of a color constant for text that native code makes. Wrath has no
/// GlobalColor rows, so there the FrameXML constant is read from `_G`.
pub(crate) fn client_color_rgba(state: &mut LuaState, name: &str) -> Option<(f64, f64, f64, f64)> {
    if !ACTIVE.publishes_global_color_rows() {
        return global_color_rgba(state, name);
    }
    let [r, g, b, a] = crate::c_api::c_ui_color::client_row(state, name)?;
    Some((r, g, b, a))
}

/// [`client_color_rgba`] as one ARGB word.
pub(crate) fn client_color_argb(state: &mut LuaState, name: &str) -> Option<u32> {
    let (r, g, b, a) = client_color_rgba(state, name)?;
    Some(u32::from_be_bytes(
        [a, r, g, b].map(|channel| (channel * 255.0).round() as u8),
    ))
}

/// RGB channels of [`client_color_rgba`].
pub(crate) fn client_color_rgb(state: &mut LuaState, name: &str) -> Option<(f64, f64, f64)> {
    client_color_rgba(state, name).map(|(r, g, b, _)| (r, g, b))
}

/// RGB channels of a named color constant, or `None` when it resolves to nil
/// or is not a color table.
pub(crate) fn global_color_rgb(state: &mut LuaState, name: &str) -> Option<(f64, f64, f64)> {
    let color = global_value(state, name);
    Some((
        color_component(state, color, "r")?,
        color_component(state, color, "g")?,
        color_component(state, color, "b")?,
    ))
}

/// RGBA channels of a named color constant; a missing alpha reads as 1.
pub(crate) fn global_color_rgba(state: &mut LuaState, name: &str) -> Option<(f64, f64, f64, f64)> {
    let color = global_value(state, name);
    let (r, g, b) = (
        color_component(state, color, "r")?,
        color_component(state, color, "g")?,
        color_component(state, color, "b")?,
    );
    Some((r, g, b, color_component(state, color, "a").unwrap_or(1.0)))
}

fn color_component(state: &mut LuaState, color: Val, channel: &str) -> Option<f64> {
    match table_get(state, color, channel) {
        Val::Num(value) => Some(value),
        _ => None,
    }
}
