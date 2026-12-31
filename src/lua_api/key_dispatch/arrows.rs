//! The arrow keys of a focused EditBox (docs/specs/editbox-arrow-pressed.md).

use super::{WowLuaEnv, unmodified_key_name};
use crate::Result;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value;
use crate::lua_api::methods::create_string;
use rilua::LuaApiMut;

/// Wrath has no arrow script, and there Up and Down recall the history also without Alt.
const HAS_ARROW_SCRIPT: bool = !matches!(ACTIVE, ClientProfile::Wrath);

impl WowLuaEnv {
    /// VERIFIED on Retail, Forever and Mists, INFERRED on the other clients except Wrath
    /// (answers 624 and 636): Up and Down move by drawn rows in a multi-line box, and recall the
    /// history with Alt in the others, both without the script. Left and Right move the caret
    /// before the script.
    pub(super) fn dispatch_editbox_arrow(&self, fid: u64, key: &str) -> Result<()> {
        let arrow = unmodified_key_name(key);
        match arrow {
            "LEFT" | "RIGHT" => self.move_editbox_caret(fid, key),
            _ if self.is_multi_line_editbox(fid) => {
                self.editbox_move_row(fid, arrow == "UP");
                return Ok(());
            }
            _ if !HAS_ARROW_SCRIPT || self.state.borrow().modifier_keys.alt => {
                return self.recall_editbox_history(fid, arrow == "UP");
            }
            _ => {}
        }
        if HAS_ARROW_SCRIPT {
            self.fire_arrow_pressed(fid, arrow)?;
        }
        Ok(())
    }

    fn is_multi_line_editbox(&self, fid: u64) -> bool {
        let sim = self.state.borrow();
        sim.widgets
            .get(fid)
            .is_some_and(|frame| frame.editbox_multi_line)
    }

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

    /// Show the next stored line. A box that blocks Lua text recalls nothing (answer 624).
    fn recall_editbox_history(&self, fid: u64, backward: bool) -> Result<()> {
        let recalled = self
            .state
            .borrow_mut()
            .widgets
            .get_mut_visual(fid)
            .filter(|frame| !frame.editbox_rejects_lua_text())
            .and_then(|frame| frame.recall_editbox_history(backward));
        if let Some(text) = recalled {
            set_frame_text_value(self.rilua_mut().state_mut(), fid, Some(text), false)?;
        }
        Ok(())
    }
}
