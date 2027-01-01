//! Frame metatable and builtin-frame initialisation.

use crate::lua_api::frame::methods::{
    button_anchor_hierarchy, core_state, map_frames, misc, text_attribute_event, widgets,
};
use crate::lua_api::methods::get_frame_env_for_debug;
use crate::lua_api::methods::registry_set;
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaApiMut, Val};
pub(crate) use sim_system::lua_api::env_init::frames::init_builtin_frames;
use sim_system::lua_api::env_init::frames::mirror_child_key;

pub(super) fn init_frame_metatable(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let frame_mt_ref = state.gc.alloc_table(rilua::vm::table::Table::new());
    let frame_mt = Val::Table(frame_mt_ref);
    registry_set(state, "__rilua_frame_mt", frame_mt);
    // The methods live only in `__index`, as in the client: the metatable itself has no method.
    let frame_index = state.gc.alloc_table(rilua::vm::table::Table::new());
    table_set_static(state, frame_mt, "__index", Val::Table(frame_index));

    super::super::timer_layout::register_layout_fns_on_table(state, frame_index)?;
    core_state::register_all(state, frame_index)?;
    misc::register_all(state, frame_index)?;
    map_frames::register_all(state, frame_index)?;
    text_attribute_event::register_all(state, frame_index)?;
    button_anchor_hierarchy::register_all(state, frame_index)?;
    widgets::register_all(state, frame_index)?;
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    crate::wrath::frame_methods::register_all(state, frame_index)?;

    state.backed_store_hook = Some(mirror_child_key);
    table_set_rust_fn_static(
        state,
        state.global,
        "__wow_get_frame_env",
        get_frame_env_for_debug,
    )?;

    // Pin the shared frame metatable and its `__index` for the lifetime
    // of the VM. Method registration only happens here at init, so the
    // pair is effectively immutable — GC never needs to walk it.
    state.gc.pin_object(Val::Table(frame_mt_ref));
    state.gc.pin_object(Val::Table(frame_index));
    Ok(())
}
