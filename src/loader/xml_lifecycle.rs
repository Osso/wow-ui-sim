//! Lifecycle script firing for XML-created frames (OnLoad, OnShow).

use crate::loader::precompiled;
use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::collect_lua_error;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct LifecycleScripts {
    pub(super) on_load: bool,
    pub(super) on_show: bool,
}

impl LifecycleScripts {
    pub(super) const fn any(self) -> bool {
        self.on_load || self.on_show
    }
}

/// Fire OnLoad and OnShow after XML creation has finished wiring children and properties.
pub fn fire_lifecycle_scripts(
    env: &LoaderEnv<'_>,
    frame_id: u64,
    name: &str,
    lifecycle: LifecycleScripts,
) {
    let _xml_load_addon_guard = crate::loader::enter_xml_load_addon_context(env);
    let _ = env.with_state(|state| {
        let Ok(frame) = frame_ref(state, frame_id) else {
            return Ok::<(), crate::Error>(());
        };
        if lifecycle.on_load {
            fire_handler(state, name, "OnLoad", precompiled::fire_onload, frame);
            crate::lua_api::frame::methods::core_state::size::mark_nearest_layout_parent_dirty(
                state, frame_id,
            );
        }
        // VERIFIED on Retail (item 75): the client reads the visibility after OnLoad.
        let is_visible = crate::lua_api::methods::borrow_state(state)
            .is_ok_and(|sim| sim.widgets.is_ancestor_visible(frame_id));
        if lifecycle.on_show && is_visible {
            fire_handler(state, name, "OnShow", precompiled::fire_onshow, frame);
        }
        Ok::<(), crate::Error>(())
    });
}

fn fire_handler(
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
