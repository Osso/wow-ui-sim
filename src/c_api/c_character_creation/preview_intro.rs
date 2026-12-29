//! The class intro of the character preview (clean-room answer 493). A rebuilt preview asks for
//! it; a later update sends the event. The simulator has no 3D model, so the preview is ready
//! at that update.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::{LuaResult, vm::state::LuaState};

const BEGIN_ANIMATIONS: &str = "CHAR_CREATE_BEGIN_ANIMATIONS";

/// A new race, class or sex replaces the preview. Its kits and auxiliary models go with it.
pub(super) fn rebuild_preview(state: &mut LuaState) -> LuaResult<()> {
    {
        let creation = &mut borrow_state_mut(state)?.character_creation;
        creation.aux_models.clear();
        creation.clear_character_kits();
        #[cfg(feature = "retail-12-1-5")]
        {
            creation.requested_ground_visual_kit = None;
        }
    }
    request(state)
}

/// Sets the one pending signal. More requests before the update give no more events.
pub(super) fn request(state: &mut LuaState) -> LuaResult<()> {
    let was_pending = {
        let creation = &mut borrow_state_mut(state)?.character_creation;
        std::mem::replace(&mut creation.intro_is_pending, true)
    };
    if !was_pending {
        defer_rust_event(state, send_pending, BEGIN_ANIMATIONS)?;
    }
    Ok(())
}

fn send_pending(state: &mut LuaState) -> LuaResult<u32> {
    let is_active = borrow_state(state)?.in_character_create;
    borrow_state_mut(state)?.character_creation.intro_is_pending = false;
    if is_active {
        fire_named_event_state(state, BEGIN_ANIMATIONS, &[]);
    }
    Ok(0)
}
