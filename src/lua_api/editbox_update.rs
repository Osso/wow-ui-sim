use rilua::{LuaApiMut, Val};
use sim_frames::lua_api::editbox_update::editbox_ids;
use sim_frames::lua_api::editbox_update::flush_updates;
use sim_frames::lua_api::editbox_update::publish_editor_scroll_range;
use sim_frames::lua_api::editbox_update::take_visible_text_change;
pub(crate) use sim_frames::lua_api::editbox_update::{
    boxes_in_walk, flush_box, flush_others, flush_state,
};

use super::env::{WowLuaAppData, WowLuaEnv};

/// The pass of every box, outside Lua.
pub(crate) fn flush(env: &WowLuaEnv) -> crate::Result<()> {
    flush_boxes(env, editbox_ids(env.state()))
}

/// The pass of the focused box, before its `OnKeyDown`.
pub(crate) fn flush_focused(env: &WowLuaEnv) -> crate::Result<()> {
    let focused = env.state().borrow().focused_frame_id;
    let mut ids = editbox_ids(env.state());
    ids.retain(|&id| Some(id) == focused);
    flush_boxes(env, ids)
}

fn flush_boxes(env: &WowLuaEnv, ids: Vec<u64>) -> crate::Result<()> {
    let fonts = {
        let mut lua = env.rilua_mut();
        lua.state_mut()
            .app_data::<WowLuaAppData>()
            .and_then(|data| data.font_system.clone())
    };
    flush_updates(env.state(), fonts.as_ref(), ids, |id, name, args| {
        if name == "OnCursorChanged" {
            publish_editor_scroll_range(env.rilua_mut().state_mut(), id)?;
        }
        env.dispatch_script_handler(id, name, args).map(|_| ())
    })
}

impl WowLuaEnv {
    /// `OnMouseDown`, then the text change of an edit box. Its cursor waits for the next pass.
    pub fn fire_mouse_down(&self, id: u64, button: Val) -> crate::Result<()> {
        self.fire_script_handler(id, "OnMouseDown", vec![button])?;
        let changed = take_visible_text_change(&mut self.state().borrow_mut(), id);
        match changed {
            Some(user_input) => {
                self.fire_script_handler(id, "OnTextChanged", vec![Val::Bool(user_input)])
            }
            None => Ok(()),
        }
    }
}
