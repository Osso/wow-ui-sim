//! Frame finalization: child creation, layers, animations, lifecycle scripts.

use std::collections::BTreeSet;
use std::time::Instant;

use crate::loader::LoadTiming;
use crate::loader::button::{
    apply_button_fonts_with_ref, apply_button_text_with_ref, apply_button_textures_with_ref,
    create_button_textures,
};
use crate::loader::error::LoadError;
use crate::loader::xml_frame_extras::{
    apply_animation_groups, apply_bar_texture, apply_colorselect_textures, apply_cooldown_xml,
    apply_thumb_texture, init_action_bar_tables,
};
use crate::loader::xml_layer_batch::{LayerOwner, create_layer_children_batched_with_name_parent};
use crate::loader::xml_lifecycle::{LifecycleScripts, fire_lifecycle_scripts};
use crate::lua_api::LoaderEnv;
use crate::xml::FrameChildElement;

use super::create_frame_from_xml_with_parent_id;

/// Create children, layers, animations, and fire lifecycle scripts with timing.
pub(super) fn finalize_frame(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    name: &str,
    subst_parent: &str,
    inherits: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let finalize_start = Instant::now();
    create_children_and_finalize(env, frame, frame_id, name, subst_parent, inherits, timing)?;
    timing.xml_frame_finalize_time += finalize_start.elapsed();
    Ok(())
}

/// Create child frames, layer children, animations, and apply button/bar textures.
fn create_children_and_finalize(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    name: &str,
    subst_parent: &str,
    inherits: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    super::super::simple_html::apply_simple_html_fonts(env, frame, frame_id)?;
    seed_child_parent_arrays(env, frame, frame_id)?;
    create_node_content(env, frame, frame_id, name, subst_parent, timing)?;
    let anim_start = Instant::now();
    // The template chain made the groups of the templates.
    apply_animation_groups(env, frame, frame_id, "")?;
    timing.frame_anim_time += anim_start.elapsed();
    let public_name = if super::super::helpers::private_xml_children() {
        subst_parent
    } else {
        name
    };
    timing.frame_button_time += apply_frame_button_extras(env, frame, frame_id, public_name)?;
    resolve_child_references(env, frame_id)?;
    fire_frame_lifecycle(env, frame, frame_id, name, inherits, timing);
    Ok(())
}

fn resolve_child_references(env: &LoaderEnv<'_>, frame_id: u64) -> Result<(), LoadError> {
    env.with_state(|state| {
        crate::lua_api::globals::template::repair_direct_child_parent_keys(state, frame_id)
            .map_err(|error| LoadError::Lua(error.to_string()))
    })?;
    env.with_state(|state| {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)
            .map_err(|error| LoadError::Lua(error.to_string()))?;
        let child_ids = sim
            .widgets
            .get(frame_id)
            .map(|frame| frame.children.clone())
            .unwrap_or_default();
        sim.widgets.reindex_anchor_dependents_for_frame(frame_id);
        for child_id in child_ids {
            sim.widgets.reindex_anchor_dependents_for_frame(child_id);
        }
        Ok::<(), LoadError>(())
    })
}

fn apply_frame_button_extras(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    name: &str,
) -> Result<std::time::Duration, LoadError> {
    let button_start = Instant::now();
    let frame_ref_name = format!("__frame_{frame_id}");
    // `CreateFrame(..., inherits)` already installs template-owned button
    // texture/text extras. The XML finalize pass should only apply the frame's
    // direct extras: a second pass makes inherited regions twice, and resets
    // what the OnLoad of a child changed on them.
    create_button_textures(env, frame, frame_id);
    apply_button_textures_with_ref(env, frame, name, frame_id)?;
    apply_button_text_with_ref(env, frame, name, &frame_ref_name)?;
    apply_button_fonts_with_ref(env, frame, name, &frame_ref_name, "")?;
    crate::loader::own_text::apply_own_text_with_ref(env, frame, name, &frame_ref_name, "")?;
    apply_bar_texture(env, frame, name, "", frame_id)?;
    apply_cooldown_xml(env, frame, "", frame_id);
    apply_thumb_texture(env, frame, name, "", frame_id)?;
    apply_colorselect_textures(env, frame, name, "", frame_id)?;
    init_action_bar_tables(env, frame, &frame_ref_name);
    Ok(button_start.elapsed())
}

fn fire_frame_lifecycle(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    name: &str,
    inherits: &str,
    timing: &mut LoadTiming,
) {
    crate::lua_api::frame::methods::widgets::find_health_bar(
        &mut env.state().borrow_mut(),
        frame_id,
    );
    let lifecycle = lifecycle_scripts(frame, inherits);
    if !lifecycle.any() {
        return;
    }

    let lifecycle_start = Instant::now();
    fire_lifecycle_scripts(env, frame_id, name, lifecycle);
    timing.frame_lifecycle_time += lifecycle_start.elapsed();
    timing.lifecycle_fire_count += 1;
}

fn lifecycle_scripts(frame: &crate::xml::FrameXml, inherits: &str) -> LifecycleScripts {
    let mut lifecycle = lifecycle_scripts_for_frame(frame);
    if inherits.is_empty() || (lifecycle.on_load && lifecycle.on_show) {
        return lifecycle;
    }

    let (inherited_on_load, inherited_on_show) = crate::xml::get_template_lifecycle_flags(inherits);
    lifecycle.on_load |= inherited_on_load;
    lifecycle.on_show |= inherited_on_show;

    lifecycle
}

fn lifecycle_scripts_for_frame(frame: &crate::xml::FrameXml) -> LifecycleScripts {
    let Some(scripts) = frame.scripts_merged() else {
        return LifecycleScripts::default();
    };
    LifecycleScripts {
        on_load: !scripts.on_load.is_empty(),
        on_show: !scripts.on_show.is_empty(),
    }
}

fn seed_child_parent_arrays(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
) -> Result<(), LoadError> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    frame
        .try_for_each_frame_element(|child_frame, _child_tag| {
            if let Some(parent_array) = child_frame.parent_array.as_ref() {
                keys.insert(parent_array.clone());
            }
            Ok::<(), crate::Error>(())
        })
        .map_err(|error| LoadError::Lua(error.to_string()))?;
    if let Some(scroll_child) = frame.scroll_child() {
        for child in &scroll_child.children {
            let Some((child_frame, _child_tag)) = child.as_frame_data() else {
                continue;
            };
            if let Some(parent_array) = child_frame.parent_array.as_ref() {
                keys.insert(parent_array.clone());
            }
        }
    }
    if keys.is_empty() {
        return Ok(());
    }

    env.with_state(|state| {
        use crate::lua_api::methods::{create_table, frame_ref, table_get, table_set};
        use rilua::Val;

        let parent =
            frame_ref(state, frame_id).map_err(|error| crate::Error::Other(error.to_string()))?;
        for key in keys {
            if matches!(table_get(state, parent, &key), Val::Table(_)) {
                continue;
            }
            let created = create_table(state);
            table_set(state, parent, &key, created);
        }
        Ok::<(), crate::Error>(())
    })
    .map_err(|error| LoadError::Lua(error.to_string()))
}

/// Create the regions and child frames of one node in file order, so that an
/// anchor finds only what the file declares before it.
fn create_node_content(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    name: &str,
    subst_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    for section in &frame.children {
        match section {
            FrameChildElement::Layers(layers) => {
                create_node_layers(env, frame, layers, frame_id, name, subst_parent, timing)?
            }
            FrameChildElement::ScrollChild(scroll_child) => create_scroll_child_elements(
                env,
                &scroll_child.children,
                frame_id,
                name,
                subst_parent,
                timing,
            )?,
            other => other.try_for_each_frame(&mut |child, tag| {
                create_single_child_frame(env, child, tag, frame_id, name, subst_parent, timing)
            })?,
        }
    }
    Ok(())
}

fn create_node_layers(
    env: &LoaderEnv<'_>,
    frame: &crate::xml::FrameXml,
    layers: &crate::xml::LayersXml,
    frame_id: u64,
    name: &str,
    subst_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let layer_start = Instant::now();
    let owner = LayerOwner::DirectXml(frame_id);
    create_layer_children_batched_with_name_parent(
        env,
        frame,
        layers,
        name,
        owner,
        subst_parent,
        timing,
    )?;
    timing.frame_layer_children_time += layer_start.elapsed();
    Ok(())
}

/// Map a FrameElement to its (FrameXml, widget_type, intrinsic_name) triple.
///
/// FrameElement-specific overrides vs the shared `widget_type_for_tag`:
/// - `DropDownToggleButton` / `EventButton` get intrinsic names (shared treats them as unknown)
pub(crate) fn frame_element_to_type<'a>(
    child_frame: &'a crate::xml::FrameXml,
    child_tag: &'static str,
) -> Option<(&'a crate::xml::FrameXml, &'static str, Option<&'static str>)> {
    let (wt, intrinsic) = match child_tag {
        "DropDownToggleButton" => ("Button", Some("DropDownToggleButton")),
        "EventButton" => ("Button", Some("EventButton")),
        _ => crate::xml::widget_type_for_tag(child_tag)?,
    };
    let intrinsic = intrinsic.or_else(|| super::registered_intrinsic_tag(child_tag));
    Some((child_frame, wt, intrinsic))
}

fn create_scroll_child_elements(
    env: &LoaderEnv<'_>,
    elements: &[crate::xml::FrameElement],
    parent_id: u64,
    parent_name: &str,
    subst_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let mut registered_scroll_child = false;
    for element in elements {
        let Some((child_frame, child_tag)) = element.as_frame_data() else {
            continue;
        };
        let child_id = create_scroll_child_element(
            env,
            child_frame,
            child_tag,
            parent_id,
            parent_name,
            subst_parent,
            timing,
        )?;
        let Some(child_id) = child_id else {
            continue;
        };
        if !registered_scroll_child {
            register_scroll_child(env, parent_id, child_id);
            registered_scroll_child = true;
        }
    }
    Ok(())
}

fn create_scroll_child_element(
    env: &LoaderEnv<'_>,
    child_frame: &crate::xml::FrameXml,
    child_tag: &'static str,
    parent_id: u64,
    parent_name: &str,
    subst_parent: &str,
    timing: &mut LoadTiming,
) -> Result<Option<u64>, LoadError> {
    let Some((child_frame, child_type, intrinsic)) = frame_element_to_type(child_frame, child_tag)
    else {
        return Ok(None);
    };
    let child = create_frame_from_xml_with_parent_id(
        env,
        child_frame,
        child_type,
        Some(parent_name),
        Some(parent_id),
        Some(subst_parent),
        intrinsic,
        timing,
    )?;
    let Some((child_id, _child_name)) = child else {
        return Ok(None);
    };
    if let Some(parent_key) = &child_frame.parent_key {
        assign_parent_key(env, parent_id, parent_key, child_id);
    }
    Ok(Some(child_id))
}

/// Create a single child frame from a FrameElement and assign parentKey.
fn create_single_child_frame(
    env: &LoaderEnv<'_>,
    child_frame: &crate::xml::FrameXml,
    child_tag: &'static str,
    parent_id: u64,
    parent_name: &str,
    subst_parent: &str,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let Some((child_frame, child_type, intrinsic)) = frame_element_to_type(child_frame, child_tag)
    else {
        return Ok(());
    };
    let child = create_frame_from_xml_with_parent_id(
        env,
        child_frame,
        child_type,
        Some(parent_name),
        Some(parent_id),
        Some(subst_parent),
        intrinsic,
        timing,
    )?;
    if let (Some((child_id, _child_name)), Some(parent_key)) = (child, &child_frame.parent_key) {
        assign_parent_key(env, parent_id, parent_key, child_id);
    }
    Ok(())
}

fn assign_parent_key(env: &LoaderEnv<'_>, parent_id: u64, parent_key: &str, child_id: u64) {
    let _ = env.with_state(|state| {
        let _ = crate::lua_api::globals::template::declare_parent_key(
            state, parent_id, parent_key, child_id,
        );
        Ok::<(), crate::Error>(())
    });
}

fn register_scroll_child(env: &LoaderEnv<'_>, parent_id: u64, child_id: u64) {
    let mut state = env.state().borrow_mut();
    crate::lua_api::frame::methods::widget_scroll::assign_scroll_child(
        &mut state, parent_id, child_id, false,
    );
}
