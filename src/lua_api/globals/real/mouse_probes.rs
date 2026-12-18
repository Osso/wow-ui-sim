//! Mouse-input probe globals backed by simulator input state.
//!
//! Migrates 2 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetCursorPosition()` → `(x, y)` in unscaled screen pixels from
//!   `SimState.mouse_position`, defaulting to `(0, 0)` when the cursor
//!   is unknown.
//! - `GetMouseFocus()`     → FrameRef for `SimState.hovered_frame`,
//!   or `nil` when the cursor isn't over any widget.

#[cfg(feature = "client-mists")]
use crate::lua_api::WowLuaEnv;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::lua_api::methods::{create_table, table_set_num};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

// INFERRED: Retail SlashCommands.lua:737–740 performs the access checks
// after resolving the named click target. Do not dispatch a click here.
#[cfg(feature = "client-retail")]
fn get_click_frame(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let target = {
        let sim = borrow_state(state)?;
        sim.widgets.get_id_by_name(&name).filter(|id| {
            sim.widgets.get(*id).is_some_and(|frame| {
                matches!(
                    frame.widget_type,
                    crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
                )
            })
        })
    };
    let value = match target {
        Some(id) => frame_ref(state, id)?,
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

// INFERRED: Retail EventImplementation.lua:119 queries the current edit box.
#[cfg(feature = "client-retail")]
fn get_current_keyboard_focus(state: &mut LuaState) -> LuaResult<u32> {
    let focused_id = borrow_state(state)?.focused_frame_id;
    let value = match focused_id {
        Some(id) => frame_ref(state, id)?,
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn register_retail_focus(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetClickFrame", get_click_frame)?;
    LuaApiMut::register_function(lua, "GetCurrentKeyBoardFocus", get_current_keyboard_focus)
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

#[cfg(feature = "client-mists")]
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) -> crate::Result<()> {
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
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "GetCursorDelta", get_cursor_delta)?;
    }
    #[cfg(feature = "client-wowforever")]
    LuaApiMut::register_function(lua, "GetCursorCenterPosition", get_cursor_center_position)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "SetCursorPosition", set_cursor_position)?;
    }
    #[cfg(feature = "client-retail")]
    register_retail_focus(lua)?;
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
