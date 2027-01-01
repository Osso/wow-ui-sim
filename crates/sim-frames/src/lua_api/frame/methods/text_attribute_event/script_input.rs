//! Input that a script handler switches on. Nothing here switches input off.
//! See `docs/specs/frame-input.md`.

use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::xml::{ScriptBodyXml, ScriptsXml};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::script_input::ScriptInput;

/// The Lua rule, for `SetScript` with a function and for `HookScript` without
/// an existing script. `OnDragStart` switches input on from XML only.
pub(super) fn switch_on_lua_script_input(
    state: &LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    if handler_name == "OnDragStart" {
        return Ok(());
    }
    let Some(input) = ScriptInput::of_handler(handler_name) else {
        return Ok(());
    };
    input.switch_on(&mut *borrow_state_mut(state)?, frame_id);
    Ok(())
}

/// The XML rule, for every route that installs `<Scripts>`: each declared
/// handler switches on its input. It reads the parsed fields, so a frame costs
/// no handler name comparison.
pub fn switch_on_xml_script_input(sim: &mut SimState, frame_id: u64, scripts: &ScriptsXml) {
    use ScriptInput::{GamePadButton, GamePadStick, Keyboard, Mouse, Wheel};
    let declared = [
        (&scripts.on_enter, Mouse),
        (&scripts.on_leave, Mouse),
        (&scripts.on_mouse_down, Mouse),
        (&scripts.on_mouse_up, Mouse),
        (&scripts.on_drag_start, Mouse),
        (&scripts.on_mouse_wheel, Wheel),
        (&scripts.on_key_down, Keyboard),
        (&scripts.on_key_up, Keyboard),
        (&scripts.on_char, Keyboard),
        (&scripts.on_game_pad_button_down, GamePadButton),
        (&scripts.on_game_pad_button_up, GamePadButton),
        (&scripts.on_game_pad_stick, GamePadStick),
    ];
    for (bodies, input) in declared {
        if bodies.last().is_some_and(switches_input_on) {
            input.switch_on(sim, frame_id);
        }
    }
}

/// `autoEnableInput="false"` stops its own script. An empty script has no handler.
fn switches_input_on(script: &ScriptBodyXml) -> bool {
    script.auto_enable_input != Some(false)
        && !crate::loader::helpers::script_clears_handler(script)
}
