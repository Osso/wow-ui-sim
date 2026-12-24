//! Shared helper functions used across submodules.

use crate::lua_api::SimState;
use crate::lua_api::frame::methods::core_state::identity::is_internal_generated_name;
use crate::lua_api::globals::create_frame::helpers_shared::{
    global_owns_name, is_retail_secure_named_object_publication, publish_global_name_if_vacant,
    publish_named_object_to_global_env, remember_ordinary_xml_name,
};
use crate::lua_api::globals::template::direct::starts_with_parent_key;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::Frame;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::borrow::Cow;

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

/// Target of an anchor argument: a frame or region, or the global name of one.
/// `None` for any other value and for a name without a region.
pub(super) fn resolve_anchor_target_id(
    state: &mut LuaState,
    frame_id: u64,
    value: Val,
) -> Option<usize> {
    if let Some(id) = extract_frame_id(state, value) {
        return Some(id as usize);
    }
    let name = val_to_string(state, value)?;
    region_id_by_name(state, frame_id, &name)
}

/// The target of `SetPoint` or `SetAllPoints`. A string must name a region at
/// the call; `None` only for a value that is neither a region nor a string.
pub(super) fn required_anchor_target_id(
    state: &mut LuaState,
    frame_id: u64,
    value: Val,
    method: &str,
) -> LuaResult<Option<usize>> {
    if let Some(id) = extract_frame_id(state, value) {
        return Ok(Some(id as usize));
    }
    match val_to_string(state, value) {
        Some(name) => required_region_id_by_name(state, frame_id, &name, method).map(Some),
        None => Ok(None),
    }
}

/// One lookup, during the call. The error has the name as the caller wrote it
/// (VERIFIED for Retail and Mists, clean-room 180).
pub(super) fn required_region_id_by_name(
    state: &mut LuaState,
    frame_id: u64,
    name: &str,
    method: &str,
) -> LuaResult<usize> {
    if let Some(id) = region_id_by_name(state, frame_id, name) {
        return Ok(id);
    }
    let label = region_label(&borrow_state(state)?, frame_id);
    Err(runtime_error(format!(
        "{label}:{method}(): Couldn't find region named '{name}'"
    )))
}

fn region_id_by_name(state: &mut LuaState, frame_id: u64, name: &str) -> Option<usize> {
    let name = expand_parent_name(&borrow_state(state).ok()?, frame_id, name);
    let key_ref = state.gc.intern_string(name.as_bytes());
    let global = state
        .gc
        .tables
        .get(state.global)
        .map(|table| table.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    extract_frame_id(state, global).map(|id| id as usize)
}

/// Replace a leading `$parent` with the name of the nearest named ancestor, or
/// `Top`. The rest is literal: a dot is a part of the global name, not a key path.
/// Unlike the names of new frames, `UIParent` is a named ancestor here.
fn expand_parent_name<'a>(sim: &SimState, frame_id: u64, name: &'a str) -> Cow<'a, str> {
    if !starts_with_parent_key(name) {
        return Cow::Borrowed(name);
    }
    let mut ancestor = parent_frame(sim, frame_id);
    while let Some(frame) = ancestor {
        if let Some(ancestor_name) = public_name(frame) {
            return Cow::Owned(format!("{ancestor_name}{}", &name[7..]));
        }
        ancestor = parent_frame(sim, frame.id);
    }
    Cow::Owned(format!("Top{}", &name[7..]))
}

fn parent_frame(sim: &SimState, frame_id: u64) -> Option<&Frame> {
    sim.widgets.get(sim.widgets.get(frame_id)?.parent_id?)
}

fn public_name(frame: &Frame) -> Option<&str> {
    let name = frame.name.as_deref()?;
    (!name.is_empty() && !is_internal_generated_name(name)).then_some(name)
}

/// How an anchor error names its object. The label of an unnamed object is INFERRED.
pub(super) fn region_label(sim: &SimState, id: u64) -> String {
    sim.widgets.get(id).map_or_else(String::new, |frame| {
        public_name(frame)
            .unwrap_or_else(|| frame.widget_type.as_str())
            .to_owned()
    })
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
pub(super) fn bind_named_region_global(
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
