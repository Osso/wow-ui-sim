//! Minimal CreateFrame helpers kept alive while the implementation moves to rilua.

use crate::lua_api::SimState;
use crate::lua_api::frame::methods::core_state::identity::is_internal_generated_name;
use crate::lua_api::globals::template::direct::starts_with_parent_key;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::widget::Frame;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::borrow::Cow;

/// Secure-mode named objects use this policy; explicit addToSecureEnv remains separate.
pub fn is_retail_secure_named_object_publication(sim: &SimState) -> bool {
    crate::client_profile::has_secure_publication_table()
        && sim.loading_addon_secure_env == Some(true)
}

pub fn remember_ordinary_xml_name(
    state: &mut LuaState,
    name: &str,
    frame_id: u64,
) -> LuaResult<()> {
    if !crate::client_profile::has_secure_publication_table() {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.xml_load_addon_depth == 0 || sim.loading_addon_secure_env != Some(false) {
        return Ok(());
    }
    if let Some(index) = sim.loading_addon_index {
        sim.addons[index as usize]
            .ordinary_xml_names
            .insert(name.to_owned(), frame_id);
    }
    Ok(())
}

pub(crate) fn publish_global_name_if_vacant(state: &mut LuaState, name: &str, value: Val) -> bool {
    if !matches!(global_value(state, name), Val::Nil) {
        return false;
    }
    set_global_value(state, name, value);
    true
}

fn set_global_value(state: &mut LuaState, name: &str, value: Val) {
    let key = state.gc.intern_string(name.as_bytes());
    let global = state.global;
    if let Some(globals) = state.gc.tables.get_mut(global) {
        let _ = globals.raw_set(Val::Str(key), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
}

pub fn publish_named_object_to_global_env(
    state: &mut LuaState,
    name: &str,
    frame_val: Val,
    only_if_vacant: bool,
) -> LuaResult<()> {
    let published = if only_if_vacant {
        publish_global_name_if_vacant(state, name, frame_val)
    } else {
        set_global_value(state, name, frame_val);
        true
    };
    if published {
        crate::lua_api::global_slots::refresh_installed_slots_for_name(state, name);
        crate::lua_api::globals::compat_overrides::record_public_global_publication(state, name)?;
    }
    Ok(())
}

/// Native publication rule for named frames and regions: an existing non-nil global stays,
/// `false` included. VERIFIED for frames and regions on Retail and Forever (clean-room items
/// 60 and 64c) and for frames on PTR and Mists (item 66a). INFERRED for regions on PTR and
/// Mists, and for both on Wrath, Era and Anniversary.
/// A simulator placeholder is not a native object, so it never keeps its name.
pub fn global_owns_name(state: &mut LuaState, name: &str) -> LuaResult<bool> {
    let existing = global_value(state, name);
    if matches!(existing, Val::Nil) {
        return Ok(false);
    }
    let existing_id = crate::lua_api::methods::extract_frame_id(state, existing);
    let sim = borrow_state(state)?;
    Ok(!existing_id
        .and_then(|id| sim.widgets.get(id))
        .is_some_and(|frame| frame.is_simulator_placeholder))
}

/// Register a region. The widget-name index stays on the object that owns the global name.
pub fn register_region(state: &mut LuaState, region: Frame) -> LuaResult<()> {
    let name_is_owned = match region.name.as_deref() {
        Some(name) => global_owns_name(state, name)?,
        None => false,
    };
    let mut sim = borrow_state_mut(state)?;
    if name_is_owned {
        sim.widgets.register_preserving_existing_name(region);
    } else {
        sim.widgets.register(region);
    }
    Ok(())
}

pub fn global_value(state: &mut LuaState, name: &str) -> Val {
    let key = state.gc.intern_string(name.as_bytes());
    state
        .gc
        .tables
        .get(state.global)
        .map_or(Val::Nil, |globals| {
            globals.get_str(key, &state.gc.string_arena)
        })
}

/// The name of an object that `$parent` and an error message can show.
pub fn public_name(frame: &Frame) -> Option<&str> {
    let name = frame.name.as_deref()?;
    (!name.is_empty() && !is_internal_generated_name(name)).then_some(name)
}

/// The parent that names an object. `UIParent` as the default for a missing parent is a rule of
/// the simulator, thus it is no ancestor here.
pub fn naming_parent(sim: &SimState, id: u64) -> Option<u64> {
    let frame = sim.widgets.get(id)?;
    frame.parent_id.filter(|_| !frame.default_parent)
}

/// Replace a leading `$parent` with the name of the nearest named ancestor, `parent_id` included,
/// or with `Top`. VERIFIED for Retail and Mists (clean-room 184): object names and anchor targets
/// have the same rule, and `UIParent` is not special.
pub fn expand_parent_name<'a>(
    sim: &SimState,
    parent_id: Option<u64>,
    name: &'a str,
) -> Cow<'a, str> {
    if !starts_with_parent_key(name) {
        return Cow::Borrowed(name);
    }
    let mut ancestor = parent_id;
    while let Some(id) = ancestor {
        if let Some(ancestor_name) = sim.widgets.get(id).and_then(public_name) {
            return replace_parent_prefix(name, ancestor_name);
        }
        ancestor = naming_parent(sim, id);
    }
    replace_parent_prefix(name, "Top")
}

/// Replace a leading `$parent`, in any case, with `parent_name`. The rest stays as written.
pub fn replace_parent_prefix<'a>(name: &'a str, parent_name: &str) -> Cow<'a, str> {
    if starts_with_parent_key(name) {
        Cow::Owned(format!("{parent_name}{}", &name["$parent".len()..]))
    } else {
        Cow::Borrowed(name)
    }
}
