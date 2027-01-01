use crate::lua_api::script_helpers::collect_lua_error;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LifecycleScripts {
    pub on_load: bool,
    pub on_show: bool,
}

impl LifecycleScripts {
    pub const fn any(self) -> bool {
        self.on_load || self.on_show
    }
}

pub fn fire_handler(
    state: &mut rilua::vm::state::LuaState,
    frame_name: &str,
    handler_name: &str,
    fire: fn(&mut rilua::vm::state::LuaState, rilua::Val) -> rilua::LuaResult<()>,
    frame: rilua::Val,
) {
    if let Err(error_text) = fire(state, frame) {
        let message = format!("[{handler_name}] {frame_name}: {error_text}");
        if collect_lua_error(state, &message) {
            eprintln!("Lua error: {message}");
        }
    }
}
