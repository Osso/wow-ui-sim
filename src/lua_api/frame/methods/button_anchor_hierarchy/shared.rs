//! Shared helper functions used across submodules.

use crate::lua_api::globals::create_frame::helpers_shared::{
    global_owns_name, is_retail_secure_named_object_publication, publish_global_name_if_vacant,
    publish_named_object_to_global_env, remember_ordinary_xml_name,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Validate one literal template and return its name if it is from the frame registry.
pub(super) fn resolve_region_frame_template(
    name: Option<&str>,
    specialized_exists: impl FnOnce(&str) -> bool,
) -> LuaResult<Option<&str>> {
    let Some(name) = name else { return Ok(None) };
    if specialized_exists(name) {
        return Ok(None);
    }
    if crate::xml::get_template(name).is_some() {
        return Ok(Some(name));
    }
    Err(crate::lua_api::globals::create_frame::unknown_child_template(name))
}

/// Extract an optional number from the stack, including numeric strings.
pub(super) fn opt_f32(state: &LuaState, index: i32) -> Option<f32> {
    crate::lua_api::frame::methods::methods_helpers::numeric_f32(state, stack_val(state, index))
}

/// Extract an optional String from the stack, returns None for non-string.
pub(super) fn opt_string(state: &LuaState, index: i32) -> Option<String> {
    match stack_val(state, index) {
        Val::Str(_) => String::from_stack(state, index).ok(),
        _ => None,
    }
}

/// Return the `$parent`-style key expression for an anchor target that could
/// not be resolved eagerly. The XML loader creates `<Layers>` regions before
/// child `<Frames>`, so a region anchor like `relativeKey="$parent.IconFrame"`
/// can reference a frame that does not exist yet at SetPoint time. The
/// expression is stored on the anchor (`Anchor.relative_to`) so
/// `resolve_named_anchor_targets_for_frame` resolves it once the template's
/// children have been created.
pub(super) fn unresolved_anchor_key_expr(state: &mut LuaState, value: Val) -> Option<String> {
    let name = val_to_string(state, value)?;
    let is_key_expr = name.starts_with("$parent") || name.starts_with("$Parent");
    is_key_expr.then_some(name)
}

pub(super) fn resolve_anchor_target_id(
    state: &mut LuaState,
    frame_id: u64,
    value: Val,
) -> Option<usize> {
    if let Some(id) = extract_frame_id(state, value) {
        return Some(id as usize);
    }

    let name = val_to_string(state, value)?;
    let key_ref = state.gc.intern_string(name.as_bytes());
    let global = state
        .gc
        .tables
        .get(state.global)
        .map(|table| table.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    if let Some(id) = extract_frame_id(state, global) {
        return Some(id as usize);
    }

    resolve_parent_key_target(state, frame_id, &name)
}

fn resolve_parent_key_target(state: &LuaState, frame_id: u64, name: &str) -> Option<usize> {
    let sim = borrow_state(state).ok()?;
    let parent_id = sim.widgets.get(frame_id)?.parent_id?;
    let parent = sim.widgets.get(parent_id)?;
    if let Some(parent_name) = parent.name.as_deref()
        && let Some(suffix) = name.strip_prefix(parent_name)
    {
        let suffix = suffix.strip_prefix('.').unwrap_or(suffix);
        if suffix.is_empty() {
            return Some(parent_id as usize);
        }
        if let Some(child_id) = parent.children_keys.get(suffix) {
            return Some(*child_id as usize);
        }
    }

    let mut current_id = parent_id;
    let trimmed = name
        .strip_prefix("$parent")
        .or_else(|| name.strip_prefix("$Parent"))
        .or_else(|| name.strip_prefix("$parentKey"))?;
    let path = trimmed.strip_prefix('.').unwrap_or(trimmed);
    if path.is_empty() {
        return Some(current_id as usize);
    }

    for segment in path.split('.') {
        if segment.is_empty() {
            continue;
        }
        let next_id = sim
            .widgets
            .get(current_id)
            .and_then(|frame| frame.children_keys.get(segment).copied())?;
        current_id = next_id;
    }
    Some(current_id as usize)
}

pub(super) fn resolve_relative_point_from_val(
    state: &mut LuaState,
    value: Val,
    default: crate::widget::AnchorPoint,
) -> LuaResult<crate::widget::AnchorPoint> {
    match value {
        Val::Nil => Ok(default),
        Val::Str(_) => {
            let point_name = val_to_string(state, value).unwrap_or_default();
            let normalized = point_name
                .split(['"', ',', ' '])
                .next()
                .unwrap_or(point_name.as_str());
            parse_anchor_point_with_compat_warning(state, normalized).ok_or_else(|| {
                runtime_error(format!(
                    "Frame:SetPoint(): Unknown region point {point_name}"
                ))
            })
        }
        _ => Ok(default),
    }
}

pub(super) fn parse_anchor_point_with_compat_warning(
    state: &mut LuaState,
    point_name: &str,
) -> Option<crate::widget::AnchorPoint> {
    let point = crate::widget::AnchorPoint::from_str(point_name)?;
    if point_name.eq_ignore_ascii_case("TOPELFT") {
        report_point_typo_compatibility(state);
    }
    Some(point)
}

fn report_point_typo_compatibility(state: &mut LuaState) {
    let message = "Plumber typo compatibility: TOPELFT resolves as TOPLEFT.".to_string();
    if let Ok(mut sim) = borrow_state_mut(state) {
        sim.console_output.push(message);
    }
}

pub(super) fn frame_global_or_ref(state: &mut LuaState, id: u64) -> LuaResult<Val> {
    let frame_name = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|frame| frame.name.clone())
    };
    if let Some(name) = frame_name {
        let key_ref = state.gc.intern_string(name.as_bytes());
        let global = state
            .gc
            .tables
            .get(state.global)
            .map(|table| table.get_str(key_ref, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        if extract_frame_id(state, global) == Some(id) {
            return Ok(global);
        }
    }
    frame_ref(state, id)
}

fn publish_retail_secure_named_child(
    state: &mut LuaState,
    name: &str,
    child_ref: Val,
    hide_from_global_env: bool,
) -> LuaResult<()> {
    if !hide_from_global_env {
        publish_global_name_if_vacant(state, name, child_ref);
    }
    crate::lua_api::globals::security::publish_secure_env_key_if_vacant(state, name, child_ref)?;
    Ok(())
}

/// Which existing global keeps a name that a new child object declares.
#[derive(Clone, Copy)]
enum ExistingGlobalPolicy {
    /// The rule of named frames and regions.
    Native,
    /// Any non-nil value, simulator placeholders included.
    Keep,
    Replace,
}

fn publish_ordinary_named_child(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
    child_ref: Val,
    policy: ExistingGlobalPolicy,
) -> LuaResult<()> {
    let published = match policy {
        ExistingGlobalPolicy::Native if global_owns_name(state, name)? => false,
        ExistingGlobalPolicy::Keep => publish_global_name_if_vacant(state, name, child_ref),
        ExistingGlobalPolicy::Native | ExistingGlobalPolicy::Replace => {
            publish_named_object_to_global_env(state, name, child_ref, false)?;
            true
        }
    };
    if published {
        remember_ordinary_xml_name(state, name, child_id)?;
    }
    Ok(())
}

fn named_child_global_publication_state(state: &mut LuaState) -> LuaResult<(bool, bool)> {
    if crate::client_profile::is_active_retail_12_1_5() {
        let sim = borrow_state(state)?;
        return Ok((
            sim.loading_hide_from_global_env,
            is_retail_secure_named_object_publication(&sim),
        ));
    }
    Ok((false, false))
}

/// Publish a named texture, mask, line or font string.
pub(crate) fn bind_named_region_global(
    state: &mut LuaState,
    name: &str,
    region_id: u64,
) -> LuaResult<()> {
    bind_named_global_with_policy(state, name, region_id, ExistingGlobalPolicy::Native)
}

/// XML-only native step: publish the declared name of a special texture (texture, name).
pub(crate) fn publish_region_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let region_id = frame_id_from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    bind_named_region_global(state, &name, region_id)?;
    Ok(0)
}

/// Publish a named animation group or control point.
pub(super) fn bind_named_child_global(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
) -> LuaResult<()> {
    bind_named_global_with_policy(state, name, child_id, ExistingGlobalPolicy::Replace)
}

pub(super) fn bind_named_animation_global(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
) -> LuaResult<()> {
    bind_named_global_with_policy(state, name, child_id, ExistingGlobalPolicy::Keep)
}

fn bind_named_global_with_policy(
    state: &mut LuaState,
    name: &str,
    child_id: u64,
    policy: ExistingGlobalPolicy,
) -> LuaResult<()> {
    let (hide_from_global_env, retail_secure_xml_name) =
        named_child_global_publication_state(state)?;
    let child_ref = frame_ref(state, child_id)?;
    if retail_secure_xml_name {
        return publish_retail_secure_named_child(state, name, child_ref, hide_from_global_env);
    }
    publish_ordinary_named_child(state, name, child_id, child_ref, policy)
}
