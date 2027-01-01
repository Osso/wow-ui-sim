//! The pointer focus and the `mouseover` unit: the unit of the explicitly protected
//! frame under the pointer (`docs/specs/mouseover-unit.md`). A scan asks the vendor
//! `SecureButton_GetModifiedUnit` for the unit of the frame and keeps the answer.

use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::frame::methods::button_anchor_hierarchy::refresh_button_font;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

/// The answer of the last scan.
#[derive(Debug, Default)]
pub struct MouseoverState {
    /// The unit token of the frame under the pointer. It can name a unit that does not exist.
    pub unit: Option<String>,
    /// The GUID of that unit; a change of it is a change of the mouseover unit.
    pub guid: Option<String>,
}

impl MouseoverState {
    pub(crate) fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
}

/// A frame that is no longer visible leaves the pointer focus at once, with
/// `OnLeave(false)`. Call it before the `OnHide` handlers. Only the next hit test
/// gives the focus to another frame.
pub fn leave_hidden_focus(state: &mut LuaState) -> LuaResult<()> {
    let taken = take_hidden_focus(&mut *borrow_state_mut(state)?);
    let Some((id, motion_scripts)) = taken else {
        return Ok(());
    };
    refresh_button_font(state, id)?;
    if motion_scripts {
        fire_script_handler_state(state, id, "OnLeave", vec![Val::Bool(false)])
            .map_err(|error| runtime_error(error.to_string()))?;
    }
    Ok(())
}

fn take_hidden_focus(sim: &mut SimState) -> Option<(u64, bool)> {
    let id = sim
        .hovered_frame
        .filter(|&id| !sim.widgets.is_ancestor_visible(id))?;
    sim.hovered_frame = None;
    let frame = sim.widgets.get(id)?;
    Some((id, frame.allows_motion_scripts()))
}
