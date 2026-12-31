//! The arrow keys of a focused EditBox (docs/specs/editbox-arrow-pressed.md).

use super::WowLuaEnv;
use crate::Result;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value;
use crate::lua_api::methods::create_string;
use rilua::LuaApiMut;

impl WowLuaEnv {
    pub(super) fn dispatch_editbox_arrow(&self, fid: u64, arrow: &str) -> Result<()> {
        let vertical = matches!(arrow, "UP" | "DOWN");
        if vertical && self.is_multi_line_editbox(fid) {
            self.editbox_move_row(fid, arrow == "UP");
            return Ok(());
        }
        if ACTIVE != ClientProfile::Wrath {
            self.fire_arrow_pressed(fid, arrow)?;
        } else if vertical {
            return self.recall_editbox_history(fid, arrow == "UP");
        }
        match arrow {
            "LEFT" => self.editbox_move_cursor(fid, -1),
            "RIGHT" => self.editbox_move_cursor(fid, 1),
            _ => Ok(()),
        }
    }

    fn is_multi_line_editbox(&self, fid: u64) -> bool {
        let sim = self.state.borrow();
        sim.widgets
            .get(fid)
            .is_some_and(|frame| frame.editbox_multi_line)
    }

    /// Neither the script nor the history takes part (clean-room answer 636).
    fn editbox_move_row(&self, fid: u64, backward: bool) {
        let mut sim = self.state.borrow_mut();
        let extends_selection = sim.modifier_keys.shift;
        let Some(frame) = sim.widgets.get_mut_visual(fid) else {
            return;
        };
        if !extends_selection {
            frame.take_editbox_selection();
        }
        frame.move_editbox_cursor_by_row(backward);
    }

    /// Arrow scripts receive the direction, not the modifier-prefixed binding key.
    fn fire_arrow_pressed(&self, fid: u64, arrow: &str) -> Result<()> {
        let arrow = create_string(self.lua.borrow_mut().state_mut(), arrow);
        self.fire_script_handler(fid, "OnArrowPressed", vec![arrow])
    }

    fn recall_editbox_history(&self, fid: u64, backward: bool) -> Result<()> {
        let recalled = self
            .state
            .borrow_mut()
            .widgets
            .get_mut_visual(fid)
            .and_then(|frame| frame.recall_editbox_history(backward));
        if let Some(text) = recalled {
            set_frame_text_value(self.rilua_mut().state_mut(), fid, Some(text), false)?;
        }
        Ok(())
    }
}
