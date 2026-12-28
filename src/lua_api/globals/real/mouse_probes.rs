//! Mouse-input probe globals backed by simulator input state.
//!
//! Migrates 2 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetCursorPosition()` → `(x, y)` in unscaled screen pixels from
//!   `SimState.mouse_position`, defaulting to `(0, 0)` when the cursor
//!   is unknown.
//! - `GetMouseFocus()`     → FrameRef for `SimState.hovered_frame`,
//!   or `nil` when the cursor isn't over any widget.

use crate::c_api::helpers::lua_text_bytes;
use crate::client_profile::ACTIVE;
use crate::lua_api::WowLuaEnv;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::lua_api::methods::{create_table, extract_frame_slot_zero_id, table_set_num};
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::{Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

fn get_cursor_position(state: &mut LuaState) -> LuaResult<u32> {
    let cursor_position = {
        let sim = borrow_state(state)?;
        sim.mouse_position
            .map(|(x, renderer_y)| (x, sim.screen_height - renderer_y))
            .unwrap_or((0.0, 0.0))
    };
    let (x, y) = cursor_position;
    state.push(Val::Num(x as f64));
    state.push(Val::Num(y as f64));
    Ok(2)
}

// INFERRED R88h117: InputDocumentation.lua:10 (Retail), :20 (Forever).
// Consume accumulated pointer movement so subsequent updates cannot reuse it.
fn get_cursor_delta(state: &mut LuaState) -> LuaResult<u32> {
    let (dx, dy) = std::mem::take(&mut borrow_state_mut(state)?.mouse_delta);
    state.push(Val::Num(f64::from(dx)));
    state.push(Val::Num(f64::from(dy)));
    Ok(2)
}

// Best guess for Forever (R88h55): the original reticle divides this Y by
// effective scale, so return the base-canvas aim position, not pointer pixels.
#[cfg(feature = "client-wowforever")]
fn get_cursor_center_position(state: &mut LuaState) -> LuaResult<u32> {
    let (x, y) = {
        let sim = borrow_state(state)?;
        let fraction = sim
            .cvars
            .get("CursorCenteredYPos")
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(|| rilua::runtime_error("CursorCenteredYPos must be numeric"))?;
        (
            f64::from(sim.screen_width) / 2.0,
            f64::from(sim.screen_height) * fraction,
        )
    };
    state.push(Val::Num(x));
    state.push(Val::Num(y));
    Ok(2)
}

#[cfg(modern_retail_api)]
fn set_cursor_position(state: &mut LuaState) -> LuaResult<u32> {
    let x = read_cursor_coordinate(state, 1)?;
    let y = read_cursor_coordinate(state, 2)?;
    let secure = rilua::api::state_is_secure(state);
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !secure {
        if !sim.plain_global_inputs.gamepad_cursor_input_available {
            // INFERRED refused calls return nothing, matching SimulateMouse*.
            return Ok(0);
        }
        sim.plain_global_inputs.gamepad_cursor_input_available = false;
    }
    // INFERRED uiUnit mapping: current unscaled screen coordinates. This
    // updates simulator input state, not the operating system pointer.
    sim.mouse_position = Some((x, sim.screen_height - y));
    Ok(0)
}

#[cfg(modern_retail_api)]
fn read_cursor_coordinate(state: &LuaState, index: i32) -> LuaResult<f32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, index))?;
    match value {
        Val::Num(value) if value.is_finite() && (value as f32).is_finite() => Ok(value as f32),
        _ => Err(rilua::runtime_error(
            "SetCursorPosition requires finite coordinates",
        )),
    }
}

/// The `/click` command (Retail `SlashCommands.lua:737`) finds its target here and then performs the
/// access checks. Do not dispatch a click here.
///
/// VERIFIED (clean-room 413): a raw read of the global, the exact own name, and a cache that keeps a
/// good result when the global changes. INFERRED: each frame type is accepted. UNKNOWN, so not
/// here: two state bits that refuse an object, a second name of an object without a name, and when
/// the cache is emptied during a session. A UI reload empties it, because the frames are gone.
fn get_click_frame(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = lua_text_bytes(state, stack_val(state, 1)) else {
        return Err(runtime_error("Usage: GetClickFrame(\"name\")"));
    };
    let name = String::from_utf8(name).unwrap_or_default();
    let target = if ACTIVE.is_examined_client() {
        click_frame(state, &name)?
    } else {
        named_button(state, &name)?
    };
    let value = match target {
        Some(id) => frame_ref(state, id)?,
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn click_frame(state: &mut LuaState, name: &str) -> LuaResult<Option<u64>> {
    if let Some(&id) = borrow_state(state)?.click_frames.get(name) {
        return Ok(Some(id));
    }
    let global = raw_global(state, name);
    let Some(id) = extract_frame_slot_zero_id(state, global) else {
        return Ok(None);
    };
    let mut sim = borrow_state_mut(state)?;
    let has_name = |frame: &Frame| frame.name.as_deref() == Some(name);
    if sim.widgets.is_frame(id) != Some(true) || !sim.widgets.get(id).is_some_and(has_name) {
        return Ok(None);
    }
    sim.click_frames.insert(name.to_owned(), id);
    Ok(Some(id))
}

fn raw_global(state: &mut LuaState, name: &str) -> Val {
    let key = state.gc.intern_string(name.as_bytes());
    let globals = state.gc.tables.get(state.global);
    globals.map_or(Val::Nil, |table| table.get_str(key, &state.gc.string_arena))
}

/// Era, Anniversary and Wrath: not examined.
fn named_button(state: &LuaState, name: &str) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    let is_button = |frame: &Frame| {
        matches!(
            frame.widget_type,
            WidgetType::Button | WidgetType::CheckButton
        )
    };
    let id = sim.widgets.get_id_by_name(name);
    Ok(id.filter(|&id| sim.widgets.get(id).is_some_and(is_button)))
}

// INFERRED: Retail EventImplementation.lua:119 queries the current edit box.
#[cfg(not(feature = "client-wrath"))]
fn get_current_keyboard_focus(state: &mut LuaState) -> LuaResult<u32> {
    let focused_id = borrow_state(state)?.focused_frame_id;
    let value = match focused_id {
        Some(id) => frame_ref(state, id)?,
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn get_mouse_focus(state: &mut LuaState) -> LuaResult<u32> {
    let hovered_id = { borrow_state(state)?.hovered_frame };
    match hovered_id {
        Some(id) => {
            let frame = frame_ref(state, id)?;
            state.push(frame);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_mouse_foci(state: &mut LuaState) -> LuaResult<u32> {
    let hovered_id = { borrow_state(state)?.hovered_frame };
    let table = create_table(state);
    if let (Some(id), Val::Table(table_ref)) = (hovered_id, table) {
        let frame = frame_ref(state, id)?;
        table_set_num(state, table_ref, 1.0, frame);
        state.push(Val::Table(table_ref));
    } else {
        state.push(table);
    }
    Ok(1)
}

fn is_mouse_button_down(state: &mut LuaState) -> LuaResult<u32> {
    let button = Option::<String>::from_stack(state, 1)?;
    let down = borrow_state(state)?
        .mouse_buttons
        .is_down(button.as_deref());
    state.push(Val::Bool(down));
    Ok(1)
}

pub(crate) fn set_cursor_visibility(state: &mut LuaState, visible: bool) -> LuaResult<()> {
    borrow_state_mut(state)?.forever_startup.cursor_visible = visible;
    Ok(())
}

fn show_cursor(state: &mut LuaState) -> LuaResult<u32> {
    set_cursor_visibility(state, true)?;
    Ok(0)
}

fn hide_cursor(state: &mut LuaState) -> LuaResult<u32> {
    set_cursor_visibility(state, false)?;
    Ok(0)
}

/// Classic Glue screens publish the cursor globals; the game screen does not.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) -> crate::Result<()> {
    if !crate::client_profile::ACTIVE.has_classic_glue() {
        return Ok(());
    }
    let mut lua = env.lua.borrow_mut();
    let registration = if is_glue {
        LuaApiMut::register_function(&mut *lua, "ShowCursor", show_cursor)?;
        LuaApiMut::register_function(&mut *lua, "HideCursor", hide_cursor)
    } else {
        LuaApiMut::set_global_val(&mut *lua, "ShowCursor", Val::Nil)?;
        LuaApiMut::set_global_val(&mut *lua, "HideCursor", Val::Nil)
    };
    registration?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetCursorPosition", get_cursor_position)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "GetCursorDelta", get_cursor_delta)?;
    }
    #[cfg(feature = "client-wowforever")]
    LuaApiMut::register_function(lua, "GetCursorCenterPosition", get_cursor_center_position)?;
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "SetCursorPosition", set_cursor_position)?;
    }
    // Wrath ChatFrame.lua resolves the target of `/click` with it.
    LuaApiMut::register_function(lua, "GetClickFrame", get_click_frame)?;
    // Wrath has no API list, and its FrameXML does not call this one.
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "GetCurrentKeyBoardFocus", get_current_keyboard_focus)?;
    LuaApiMut::register_function(lua, "GetMouseFocus", get_mouse_focus)?;
    LuaApiMut::register_function(lua, "GetMouseFoci", get_mouse_foci)?;
    LuaApiMut::register_function(lua, "IsMouseButtonDown", is_mouse_button_down)?;
    if cfg!(feature = "client-wowforever") {
        // Share the visibility state queried by IsCursorVisible and the reticle;
        // gamepad cursor-control capability remains a separate input.
        LuaApiMut::register_function(lua, "ShowCursor", show_cursor)?;
        LuaApiMut::register_function(lua, "HideCursor", hide_cursor)?;
    }
    Ok(())
}
