use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_scripts_for_dispatch, run_script_entry_reporting,
};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn fire_focus_script(state: &mut LuaState, id: u64, handler_name: &str) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let args = [frame_ref(state, id)?];
    for_each_dispatch_script(state, &handlers, &args, |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &args);
        Ok(())
    })
}

/// Release the keyboard focus when the focused widget is no longer visible. Call this after
/// a change of visibility or parentage and before the OnHide handlers: the client fires
/// OnEditFocusLost first, and HasFocus() is false in both (VERIFIED on Retail 12.1.5.70688
/// and Mists 5.5.4.70631, INFERRED on the other clients). Reads only the focused frame and
/// its ancestors.
pub fn release_invisible_focus(state: &mut LuaState) -> LuaResult<()> {
    let invisible = {
        let sim = borrow_state(state)?;
        sim.focused_frame_id
            .filter(|&id| !sim.widgets.is_ancestor_visible(id))
    };
    match invisible {
        Some(id) => release_focus(state, id),
        None => Ok(()),
    }
}

/// Drop the focus if `id` still has it, then fire OnEditFocusLost.
pub fn release_focus(state: &mut LuaState, id: u64) -> LuaResult<()> {
    if drop_editbox_focus(state, id)? {
        fire_focus_script(state, id, "OnEditFocusLost")?;
    }
    Ok(())
}

fn drop_editbox_focus(state: &mut LuaState, id: u64) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if sim.focused_frame_id != Some(id) {
        return Ok(false);
    }
    sim.focused_frame_id = None;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.editbox_focused = false;
    }
    sim.widgets.mark_visual_dirty(id);
    Ok(true)
}
