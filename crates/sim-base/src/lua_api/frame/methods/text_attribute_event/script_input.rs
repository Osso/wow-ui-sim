//! Input that a script handler switches on. Nothing here switches input off.
//! See `docs/specs/frame-input.md`.

use crate::lua_api::SimState;

#[derive(Clone, Copy)]
pub enum ScriptInput {
    /// Mouse clicks and mouse motion.
    Mouse,
    Wheel,
    /// Key and character input. The simulator has one flag for both.
    Keyboard,
    GamePadButton,
    GamePadStick,
}

impl ScriptInput {
    pub fn of_handler(handler_name: &str) -> Option<Self> {
        Some(match handler_name {
            "OnEnter" | "OnLeave" | "OnMouseDown" | "OnMouseUp" | "OnDragStart" => Self::Mouse,
            "OnMouseWheel" => Self::Wheel,
            "OnKeyDown" | "OnKeyUp" | "OnChar" => Self::Keyboard,
            "OnGamePadButtonDown" | "OnGamePadButtonUp" => Self::GamePadButton,
            "OnGamePadStick" | "OnGamepadStick" => Self::GamePadStick,
            _ => return None,
        })
    }

    pub fn switch_on(self, sim: &mut SimState, frame_id: u64) {
        sim.change_hit_grid_input(frame_id, |frame| match self {
            Self::Mouse => frame.set_mouse_enabled(true),
            Self::Wheel => frame.mouse_wheel_enabled = true,
            Self::Keyboard => frame.keyboard_enabled = true,
            Self::GamePadButton => frame.gamepad_button_enabled = true,
            Self::GamePadStick => frame.gamepad_stick_enabled = true,
        });
    }
}
