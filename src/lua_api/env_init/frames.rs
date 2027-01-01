//! Frame metatable and builtin-frame initialisation.

use crate::lua_api::frame::methods::{
    button_anchor_hierarchy, core_state, map_frames, misc, text_attribute_event, widgets,
};
use crate::lua_api::methods::{
    borrow_state_mut, extract_frame_id, get_frame_env_for_debug, registry_set, table_set_static,
    val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::{LuaApiMut, Val};
use std::cell::RefCell;
use std::rc::Rc;

use super::super::builtin_frames::create_builtin_frames;
use super::super::state::SimState;

/// Create built-in frames in the widget registry before Lua loads.
/// Registers a `__BuiltIn` pseudo-addon as their owner.
pub(crate) fn init_builtin_frames(state: &Rc<RefCell<SimState>>) {
    let mut s = state.borrow_mut();
    let owner = s.addons.len() as u16;
    s.addons.push(super::super::AddonInfo {
        folder_name: "__BuiltIn".to_string(),
        title: "Built-in Frames".to_string(),
        enabled: true,
        loaded: true,
        ..Default::default()
    });
    let (w, h) = (s.screen_width, s.screen_height);
    create_builtin_frames(&mut s.widgets, w, h, owner);
}

/// Only simulator bootstrap has run here; addon Lua/XML definitions start later.
/// Include Lua-created workaround frames as well as the Rust builtin stand-ins.
pub(super) fn mark_bootstrap_frame_placeholders(state: &Rc<RefCell<SimState>>) {
    let mut sim = state.borrow_mut();
    let ids: Vec<_> = sim.widgets.iter_ids().collect();
    for id in ids {
        if let Some(frame) = sim.widgets.get_mut(id) {
            frame.is_simulator_placeholder = true;
        }
    }
}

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

/// A store into a frame table as a function: it mirrors the child keys, and it does not look at
/// the metatable.
pub(super) fn frame_field_store(state: &mut rilua::vm::state::LuaState) -> Val {
    crate::lua_api::script_helpers::new_rust_script_closure(
        state,
        store_frame_field,
        "StoreFrameField",
        Vec::new(),
    )
}

fn store_frame_field(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let frame_val = stack_val(state, 1);
    let (Val::Table(table_ref), Some(_)) = (frame_val, extract_frame_id(state, frame_val)) else {
        return Ok(0);
    };
    let key_val = stack_val(state, 2);
    let value = stack_val(state, 3);

    assign_frame_table_field(state, table_ref, key_val, value);
    rilua::api::taint_newindex_store(state, table_ref, key_val);
    mirror_child_key(state, table_ref, key_val, value)?;
    Ok(0)
}

/// Mirror a new field of a frame table into the widget registry: `parent.Key = child`.
/// The VM calls it after the store, so the metatable of a frame has no `__newindex`, as in the client.
fn mirror_child_key(
    state: &mut rilua::vm::state::LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    key_val: Val,
    value: Val,
) -> rilua::LuaResult<()> {
    let Some(parent_id) = extract_frame_id(state, Val::Table(table_ref)) else {
        return Ok(());
    };
    let Some(key) = string_key(state, key_val) else {
        return Ok(());
    };
    if let Some(child_id) = extract_frame_id(state, value) {
        sync_child_key(state, parent_id, child_id, key)
    } else {
        remove_child_key(state, parent_id, &key)
    }
}

#[cfg_attr(feature = "rehash-stats", track_caller)]
fn assign_frame_table_field(
    state: &mut rilua::vm::state::LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    key_val: Val,
    value: Val,
) {
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(key_val, value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

fn string_key(state: &mut rilua::vm::state::LuaState, key_val: Val) -> Option<String> {
    matches!(key_val, Val::Str(_))
        .then(|| val_to_string(state, key_val))
        .flatten()
}

fn sync_child_key(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    child_id: u64,
    key: String,
) -> rilua::LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if sim.widgets.is_other_button_slot(parent_id, &key, child_id) {
        return Ok(());
    }
    if let Some(parent) = sim.widgets.get_mut(parent_id) {
        parent.children_keys.insert(key.clone(), child_id);
    }
    if let Some(child) = sim.widgets.get_mut(child_id) {
        child.parent_key.get_or_insert(key.clone());
    }
    Ok(())
}

fn remove_child_key(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    key: &str,
) -> rilua::LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let has_key = sim
        .widgets
        .get(parent_id)
        .is_some_and(|parent| parent.children_keys.contains_key(key));
    if !has_key || sim.widgets.button_slot(parent_id, key).is_some() {
        return Ok(());
    }
    if let Some(parent) = sim.widgets.get_mut(parent_id) {
        parent.children_keys.remove(key);
    }
    Ok(())
}
