//! Minimal CreateFrame helpers kept alive while the implementation moves to rilua.

use crate::lua_api::SimState;
use crate::lua_api::frame::methods::core_state::identity::is_internal_generated_name;
use crate::lua_api::globals::template::direct::starts_with_parent_key;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_ref, get_or_create_frame_fields,
    sync_child_to_rilua,
};
use crate::widget::{AnchorPoint, Frame, FrameStrata, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::native_widget::NativeWidget;
use std::borrow::Cow;

fn build_initial_frame(
    state: &mut LuaState,
    widget_type: WidgetType,
    frame_type: &str,
    name: Option<String>,
    parent_id: Option<u64>,
    id: Option<i32>,
) -> LuaResult<Frame> {
    let mut frame = Frame::new(widget_type, name, parent_id);
    if widget_type == WidgetType::GameTooltip {
        frame.frame_strata = FrameStrata::Tooltip;
        frame.has_fixed_frame_strata = true;
    }
    if should_preserve_object_type_name(widget_type, frame_type) {
        let native = NativeWidget::find_ignoring_case(frame_type);
        frame.object_type_name = Some(native.map_or(frame_type, |widget| widget.name).to_string());
    }
    apply_addon_ownership(state, parent_id, &mut frame)?;
    if let Some(user_id) = id {
        frame.user_id = user_id;
    }
    Ok(frame)
}

fn initialize_created_frame(
    state: &mut LuaState,
    widget_type: WidgetType,
    frame_id: u64,
) -> LuaResult<()> {
    install_default_children(state, widget_type, frame_id)?;
    crate::lua_api::frame::methods::misc::group_timer::install_scenario_blob_methods(
        state, frame_id,
    )?;
    mark_loading_forbidden_object_table_scope(state, frame_id)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::lua_api::globals::real::tabard_vendor::install_for_tabard_model(state, frame_id)?;
    if widget_type == WidgetType::MessageFrame {
        crate::lua_api::frame::methods::widgets::message_frame::install_message_frame_fields(
            state, frame_id,
        )?;
    }
    Ok(())
}

pub fn create_frame_instance(
    state: &mut LuaState,
    widget_type: WidgetType,
    frame_type: &str,
    name: Option<String>,
    parent_id: Option<u64>,
    parent_explicit: bool,
    id: Option<i32>,
) -> LuaResult<u64> {
    let mut frame =
        build_initial_frame(state, widget_type, frame_type, name.clone(), parent_id, id)?;
    frame.default_parent = parent_id.is_some() && !parent_explicit;

    let preserve_existing_name_binding = should_preserve_existing_frame_name(state, &name)?;
    let (frame_id, replaced_placeholder) = register_new_frame_instance(
        state,
        frame,
        parent_id,
        parent_explicit,
        preserve_existing_name_binding,
    )?;
    initialize_created_frame(state, widget_type, frame_id)?;
    finish_frame_global_registration(
        state,
        name.as_deref(),
        frame_id,
        preserve_existing_name_binding,
        replaced_placeholder,
    )?;
    Ok(frame_id)
}

fn register_new_frame_instance(
    state: &mut LuaState,
    frame: Frame,
    parent_id: Option<u64>,
    parent_explicit: bool,
    preserve_existing_name_binding: bool,
) -> LuaResult<(u64, Option<u64>)> {
    let frame_id = frame.id;
    let replaced_placeholder = register_and_attach_parent(
        state,
        frame,
        parent_id,
        parent_explicit,
        frame_id,
        preserve_existing_name_binding,
    )?;
    Ok((frame_id, replaced_placeholder))
}

fn finish_frame_global_registration(
    state: &mut LuaState,
    name: Option<&str>,
    frame_id: u64,
    preserve_existing_name_binding: bool,
    replaced_placeholder: Option<u64>,
) -> LuaResult<()> {
    register_global_name(
        state,
        name,
        frame_id,
        preserve_existing_name_binding,
        replaced_placeholder,
    )?;
    if let (Some(name), Some(placeholder)) = (name, replaced_placeholder) {
        rebind_secure_env_placeholder(state, name, placeholder, frame_id)?;
    }
    Ok(())
}

fn mark_loading_forbidden_object_table_scope(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let use_forbidden_object_table = borrow_state(state)?.loading_use_forbidden_object_table;
    if use_forbidden_object_table {
        mark_frame_uses_forbidden_object_table(state, frame_id);
    }
    Ok(())
}

pub(crate) fn mark_frame_uses_forbidden_object_table(state: &mut LuaState, frame_id: u64) {
    let fields = get_or_create_frame_fields(state, frame_id);
    let marker_key = create_string(state, "__wowUseForbiddenObjectTable");
    if let Val::Table(fields_ref) = fields {
        if let Some(table) = state.gc.tables.get_mut(fields_ref) {
            let _ = table.raw_set(marker_key, Val::Bool(true), &state.gc.string_arena);
        }
        state.gc.barrier_back(fields_ref);
    }
}

fn install_default_children(
    state: &mut LuaState,
    widget_type: WidgetType,
    frame_id: u64,
) -> LuaResult<()> {
    if widget_type == WidgetType::EditBox {
        register_named_child(state, frame_id, "Text", WidgetType::FontString, false)?;
        return Ok(());
    }

    if widget_type != WidgetType::Slider {
        return Ok(());
    }

    for key in ["Low", "High", "Text"] {
        register_named_child(state, frame_id, key, WidgetType::FontString, true)?;
    }
    if !crate::client_profile::ACTIVE.creates_slider_thumb_lazily() {
        register_named_child(state, frame_id, "ThumbTexture", WidgetType::Texture, true)?;
    }
    Ok(())
}

fn register_named_child(
    state: &mut LuaState,
    parent_id: u64,
    key: &str,
    child_type: WidgetType,
    anchor_slider_label: bool,
) -> LuaResult<u64> {
    let mut child = Frame::new(child_type, None, Some(parent_id));
    child.parent_key = Some(key.to_string());
    if anchor_slider_label {
        anchor_slider_label_child(&mut child, parent_id, key);
    }
    let child_id = child.id;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.widgets.register(child);
        sim.widgets.add_child(parent_id, child_id);
        if let Some(parent) = sim.widgets.get_mut_visual(parent_id) {
            parent.children_keys.insert(key.to_string(), child_id);
        }
    }
    sync_child_to_rilua(state, parent_id, key, child_id)?;
    Ok(child_id)
}

fn anchor_slider_label_child(child: &mut Frame, parent_id: u64, key: &str) {
    let anchor = match key {
        "Low" => Some((AnchorPoint::TopLeft, AnchorPoint::BottomLeft)),
        "High" => Some((AnchorPoint::TopRight, AnchorPoint::BottomRight)),
        "Text" => Some((AnchorPoint::Bottom, AnchorPoint::Top)),
        _ => None,
    };
    if let Some((point, relative_point)) = anchor {
        child.set_point(point, Some(parent_id as usize), relative_point, 0.0, 0.0);
    }
}

fn should_preserve_object_type_name(widget_type: WidgetType, frame_type: &str) -> bool {
    if widget_type.as_str().eq_ignore_ascii_case(frame_type) {
        return false;
    }
    if crate::xml::get_template(frame_type).is_some_and(|entry| entry.frame.intrinsic == Some(true))
    {
        return false;
    }

    !matches!(
        frame_type.to_ascii_lowercase().as_str(),
        "containedalertframe"
            | "dropdownbutton"
            | "dropdowntogglebutton"
            | "eventbutton"
            | "itembutton"
    )
}

fn apply_addon_ownership(
    state: &mut LuaState,
    parent_id: Option<u64>,
    frame: &mut Frame,
) -> LuaResult<()> {
    let sim = borrow_state_mut(state)?;
    let parent_forbidden = parent_id
        .and_then(|parent_id| sim.widgets.get(parent_id))
        .is_some_and(|parent| parent.forbidden);
    frame.owner_addon = sim
        .loading_addon_index
        .or(sim.executing_addon_index)
        .or_else(|| parent_id.and_then(|pid| sim.widgets.get(pid).and_then(|f| f.owner_addon)));
    frame.full_lockdown = sim.loading_full_lockdown;
    frame.forbidden = sim.loading_forbidden || parent_forbidden;
    Ok(())
}

fn register_and_attach_parent(
    state: &mut LuaState,
    frame: Frame,
    parent_id: Option<u64>,
    parent_explicit: bool,
    frame_id: u64,
    preserve_existing_name_binding: bool,
) -> LuaResult<Option<u64>> {
    let mut sim = borrow_state_mut(state)?;
    let replaced_frame_id =
        find_replaced_placeholder_id(&sim, &frame, frame_id, preserve_existing_name_binding);
    if preserve_existing_name_binding {
        sim.widgets.register_preserving_existing_name(frame);
    } else {
        sim.widgets.register(frame);
    }
    if let Some(replaced_frame_id) = replaced_frame_id {
        retire_replaced_named_frame(&mut sim, replaced_frame_id, frame_id);
    }
    sim.invalidate_strata_buckets();
    let Some(parent_id) = parent_id else {
        return Ok(replaced_frame_id);
    };
    sim.widgets.add_child(parent_id, frame_id);
    inherit_parent_render_state(&mut sim, frame_id, parent_id, parent_explicit);
    Ok(replaced_frame_id)
}

/// The secure environment snapshots `_G` at startup, so it can still hold a
/// simulator placeholder that XML has since replaced (e.g. EditModeManagerFrame).
/// Secure code must see the replacement, as it would without a placeholder.
fn rebind_secure_env_placeholder(
    state: &mut LuaState,
    name: &str,
    placeholder_id: u64,
    frame_id: u64,
) -> LuaResult<()> {
    let Ok(secureenv) = crate::lua_api::globals::security::secure_env_table(state) else {
        return Ok(());
    };
    let key = state.gc.intern_string(name.as_bytes());
    let secure_value = state.gc.tables.get(secureenv).map_or(Val::Nil, |table| {
        table.get(Val::Str(key), &state.gc.string_arena)
    });
    if crate::lua_api::methods::extract_frame_id(state, secure_value) != Some(placeholder_id) {
        return Ok(());
    }
    let frame_val = frame_ref(state, frame_id)?;
    crate::lua_api::globals::security::set_secure_env_key_state(state, name, frame_val)
}

fn find_replaced_placeholder_id(
    sim: &SimState,
    frame: &Frame,
    frame_id: u64,
    preserve_existing_name_binding: bool,
) -> Option<u64> {
    if preserve_existing_name_binding {
        return None;
    }
    frame
        .name
        .as_deref()
        .and_then(|name| sim.widgets.get_id_by_name(name))
        .filter(|existing_id| *existing_id != frame_id)
        .filter(|existing_id| {
            sim.widgets
                .get(*existing_id)
                .is_some_and(|existing| existing.is_simulator_placeholder)
        })
}

fn inherit_parent_render_state(
    sim: &mut SimState,
    frame_id: u64,
    parent_id: u64,
    parent_explicit: bool,
) {
    let Some(parent) = sim.widgets.get(parent_id) else {
        return;
    };
    let parent_strata = parent.frame_strata;
    let parent_level = parent.frame_level;
    let parent_alpha = parent.effective_alpha;
    let parent_scale = parent.effective_scale;

    let Some(child) = sim.widgets.get_mut_visual(frame_id) else {
        return;
    };
    if !child.has_fixed_frame_strata {
        child.frame_strata = parent_strata;
    }
    if parent_explicit {
        child.frame_level = parent_level + 1;
    }
    child.effective_alpha = if child.visible {
        parent_alpha * child.alpha
    } else {
        0.0
    };
    child.effective_scale = parent_scale * child.scale;
}

fn retire_replaced_named_frame(sim: &mut SimState, old_frame_id: u64, new_frame_id: u64) {
    let old_parent_id = sim
        .widgets
        .get(old_frame_id)
        .and_then(|frame| frame.parent_id);
    let Some((old_children, old_children_keys)) = detach_retired_frame(sim, old_frame_id) else {
        return;
    };
    detach_retired_frame_from_parent(sim, old_parent_id, old_frame_id);
    migrate_retired_children(sim, new_frame_id, old_children, old_children_keys);
    sim.visible_on_update_cache = None;
    sim.invalidate_strata_buckets();
    sim.widgets.wake_deferred_roots_in_subtree(new_frame_id);
}

fn detach_retired_frame(
    sim: &mut SimState,
    old_frame_id: u64,
) -> Option<(Vec<u64>, std::collections::HashMap<String, u64>)> {
    let old_frame = sim.widgets.get_mut_visual(old_frame_id)?;
    old_frame.visible = false;
    old_frame.effective_alpha = 0.0;
    old_frame.parent_id = None;
    Some((
        std::mem::take(&mut old_frame.children),
        std::mem::take(&mut old_frame.children_keys),
    ))
}

fn detach_retired_frame_from_parent(
    sim: &mut SimState,
    old_parent_id: Option<u64>,
    old_frame_id: u64,
) {
    if let Some(old_parent_id) = old_parent_id
        && let Some(old_parent) = sim.widgets.get_mut(old_parent_id)
    {
        old_parent
            .children
            .retain(|child_id| *child_id != old_frame_id);
        old_parent
            .children_keys
            .retain(|_, child_id| *child_id != old_frame_id);
    }
}

fn migrate_retired_children(
    sim: &mut SimState,
    new_frame_id: u64,
    old_children: Vec<u64>,
    old_children_keys: std::collections::HashMap<String, u64>,
) {
    for child_id in old_children {
        sim.widgets.add_child(new_frame_id, child_id);
    }
    if let Some(new_frame) = sim.widgets.get_mut(new_frame_id) {
        for (key, child_id) in old_children_keys {
            new_frame.children_keys.entry(key).or_insert(child_id);
        }
    }
}

/// Secure-mode named objects use this policy; explicit addToSecureEnv remains separate.
pub(crate) fn is_retail_secure_named_object_publication(sim: &SimState) -> bool {
    crate::client_profile::is_active_retail_12_1_5() && sim.loading_addon_secure_env == Some(true)
}

pub(crate) fn remember_ordinary_xml_name(
    state: &mut LuaState,
    name: &str,
    frame_id: u64,
) -> LuaResult<()> {
    if !crate::client_profile::is_active_retail_12_1_5() {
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

pub(crate) fn publish_named_object_to_global_env(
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

fn publish_named_frame_to_secure_env(
    state: &mut LuaState,
    name: &str,
    frame_val: Val,
    add_to_secure_env: bool,
    only_if_vacant: bool,
) -> LuaResult<()> {
    if only_if_vacant {
        crate::lua_api::globals::security::publish_secure_env_key_if_vacant(
            state, name, frame_val,
        )?;
    } else if add_to_secure_env {
        crate::lua_api::globals::security::set_secure_env_key_state(state, name, frame_val)?;
    }
    Ok(())
}

fn register_global_name(
    state: &mut LuaState,
    name: Option<&str>,
    frame_id: u64,
    preserve_existing_name_binding: bool,
    replaced_placeholder: Option<u64>,
) -> LuaResult<()> {
    let Some(name) = name else {
        return Ok(());
    };
    if skip_named_publication(name, preserve_existing_name_binding) {
        return Ok(());
    }
    let frame_val = frame_ref(state, frame_id)?;
    let (hide, add_secure, only_vacant) = publication_flags(state)?;
    if !hide && !preserve_existing_name_binding {
        let public_val = publication_frame_view(state, frame_id, frame_val)?;
        bind_created_public_frame(state, name, public_val, only_vacant, replaced_placeholder)?;
        remember_ordinary_xml_name(state, name, frame_id)?;
    }
    publish_named_frame_to_secure_env(state, name, frame_val, add_secure, only_vacant)
}

fn skip_named_publication(name: &str, preserve_existing_name_binding: bool) -> bool {
    preserve_existing_name_binding && matches!(name, "UIParent" | "WorldFrame")
}

fn publication_flags(state: &mut LuaState) -> LuaResult<(bool, bool, bool)> {
    let sim = borrow_state(state)?;
    Ok((
        sim.loading_hide_from_global_env,
        sim.loading_add_to_secure_env,
        is_retail_secure_named_object_publication(&sim),
    ))
}

#[cfg(feature = "forbidden-aspects")]
fn publication_frame_view(state: &mut LuaState, frame_id: u64, frame_val: Val) -> LuaResult<Val> {
    let forbidden = borrow_state(state)?
        .widgets
        .get(frame_id)
        .is_some_and(|frame| frame.forbidden);
    if forbidden {
        return crate::lua_api::script_object_transfer::project_forbidden_frame(state, frame_val);
    }
    Ok(frame_val)
}

#[cfg(not(feature = "forbidden-aspects"))]
fn publication_frame_view(_state: &mut LuaState, _frame_id: u64, frame_val: Val) -> LuaResult<Val> {
    Ok(frame_val)
}

fn bind_created_public_frame(
    state: &mut LuaState,
    name: &str,
    frame: Val,
    only_if_vacant: bool,
    replaced_placeholder: Option<u64>,
) -> LuaResult<()> {
    if let Some(placeholder_id) = replaced_placeholder {
        publish_global_replacement_if_placeholder(state, name, frame, placeholder_id)
    } else {
        publish_named_object_to_global_env(state, name, frame, only_if_vacant)
    }
}

fn publish_global_replacement_if_placeholder(
    state: &mut LuaState,
    name: &str,
    frame_val: Val,
    placeholder_id: u64,
) -> LuaResult<()> {
    let current = global_value(state, name);
    if matches!(current, Val::Nil)
        || crate::lua_api::methods::extract_frame_id(state, current) == Some(placeholder_id)
    {
        publish_named_object_to_global_env(state, name, frame_val, false)?;
    }
    Ok(())
}

/// Whether the widget-name index and the global stay on an earlier object.
fn should_preserve_existing_frame_name(
    state: &mut LuaState,
    name: &Option<String>,
) -> LuaResult<bool> {
    let Some(name) = name.as_deref() else {
        return Ok(false);
    };
    let (existing_id, existing_is_placeholder) = existing_frame_name_state(state, name)?;
    if matches!(name, "UIParent" | "WorldFrame") {
        return Ok(existing_id.is_some());
    }
    if existing_is_placeholder {
        return Ok(false);
    }
    global_owns_name(state, name)
}

/// Native publication rule for named frames and regions: an existing non-nil global stays,
/// `false` included. VERIFIED for frames and regions on Retail and Forever (clean-room items
/// 60 and 64c) and for frames on PTR and Mists (item 66a). INFERRED for regions on PTR and
/// Mists, and for both on Wrath, Era and Anniversary.
/// A simulator placeholder is not a native object, so it never keeps its name.
pub(crate) fn global_owns_name(state: &mut LuaState, name: &str) -> LuaResult<bool> {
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
pub(crate) fn register_region(state: &mut LuaState, region: Frame) -> LuaResult<()> {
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

fn existing_frame_name_state(state: &mut LuaState, name: &str) -> LuaResult<(Option<u64>, bool)> {
    let sim = borrow_state(state)?;
    let existing_id = sim.widgets.get_id_by_name(name);
    let is_placeholder = existing_id
        .and_then(|id| sim.widgets.get(id))
        .is_some_and(|frame| frame.is_simulator_placeholder);
    Ok((existing_id, is_placeholder))
}

fn global_value(state: &mut LuaState, name: &str) -> Val {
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
pub(crate) fn public_name(frame: &Frame) -> Option<&str> {
    let name = frame.name.as_deref()?;
    (!name.is_empty() && !is_internal_generated_name(name)).then_some(name)
}

/// The parent that names an object. `UIParent` as the default for a missing parent is a rule of
/// the simulator, thus it is no ancestor here.
pub(crate) fn naming_parent(sim: &SimState, id: u64) -> Option<u64> {
    let frame = sim.widgets.get(id)?;
    frame.parent_id.filter(|_| !frame.default_parent)
}

/// Replace a leading `$parent` with the name of the nearest named ancestor, `parent_id` included,
/// or with `Top`. VERIFIED for Retail and Mists (clean-room 184): object names and anchor targets
/// have the same rule, and `UIParent` is not special.
pub(crate) fn expand_parent_name<'a>(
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
pub(crate) fn replace_parent_prefix<'a>(name: &'a str, parent_name: &str) -> Cow<'a, str> {
    if starts_with_parent_key(name) {
        Cow::Owned(format!("{parent_name}{}", &name["$parent".len()..]))
    } else {
        Cow::Borrowed(name)
    }
}
