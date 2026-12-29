//! Template helpers shared by the rilua loader/runtime path.

pub(crate) mod direct;

use crate::lua_api::methods::{frame_ref, sync_child_to_rilua, table_set, taint_loader_field};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn set_intrinsic(state: &mut LuaState, frame_id: u64, base: &str) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    let value = crate::lua_api::methods::create_string(state, base);
    table_set(state, frame, "intrinsic", value);
    // Wrath's row lifecycle and method index distinguish this XML alias in Rust.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath
        || base != "ScrollingMessageFrame"
    {
        return Ok(());
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(frame_id) {
        frame.object_type_name = Some(base.to_string());
    }
    drop(sim);
    if let rilua::Val::Table(table) = frame {
        crate::lua_api::methods::attach_frame_metatable(state, table, frame_id)?;
    }
    Ok(())
}

/// Store `child_id` under `parent_key` on `parent_id`. The key is literal: the client does
/// not expand `$parent` and does not split dots.
pub fn assign_parent_key(
    state: &mut LuaState,
    parent_id: u64,
    parent_key: &str,
    child_id: u64,
) -> LuaResult<()> {
    {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        if let Some(parent) = sim.widgets.get_mut_visual(parent_id) {
            parent
                .children_keys
                .insert(parent_key.to_string(), child_id);
        }
        if sim.widgets.get(child_id).and_then(|child| child.parent_id) == Some(parent_id)
            && let Some(child) = sim.widgets.get_mut_visual(child_id)
        {
            child.parent_key = Some(parent_key.to_string());
        }
    }

    sync_child_to_rilua(state, parent_id, parent_key, child_id)
}

/// A parentKey that a loader declares: the client stores it under the source of
/// the declaration. Repairs and method-made children do not tag the slot.
pub fn declare_parent_key(
    state: &mut LuaState,
    parent_id: u64,
    parent_key: &str,
    child_id: u64,
) -> LuaResult<()> {
    assign_parent_key(state, parent_id, parent_key, child_id)?;
    taint_loader_field(state, parent_id, parent_key)
}

pub fn repair_direct_child_parent_keys(state: &mut LuaState, parent_id: u64) -> LuaResult<()> {
    let repairs = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        let Some(parent) = sim.widgets.get(parent_id) else {
            return Ok(());
        };
        let ancestor = (parent.name.is_none() && crate::loader::helpers::private_xml_children())
            .then(|| {
                use crate::lua_api::globals::create_frame::{expand_parent_name, naming_parent};
                expand_parent_name(&sim, naming_parent(&sim, parent.id), "$parent")
            });
        collect_direct_child_key_repairs(
            &sim.widgets,
            parent,
            parent.name.as_deref().or(ancestor.as_deref()),
        )
    };

    for (key, child_id) in repairs {
        assign_parent_key(state, parent_id, &key, child_id)?;
    }

    Ok(())
}

fn collect_direct_child_key_repairs(
    widgets: &crate::widget::WidgetRegistry,
    parent: &crate::widget::Frame,
    name: Option<&str>,
) -> Vec<(String, u64)> {
    // Later XML declarations override inherited children with the same key.
    // Keep the last declaration, but apply repairs in original child order.
    let mut seen = std::collections::HashSet::new();
    let mut repairs: Vec<_> = parent
        .children
        .iter()
        .rev()
        .filter_map(|child_id| {
            let child = widgets.get(*child_id)?;
            let key = direct_child_key(parent, name, child)?;
            let present = parent.children_keys.get(&key);
            if !seen.insert(key.clone())
                || present == Some(child_id)
                || present.is_some_and(|&child| is_thumb(widgets, &key, child))
                || present.is_some_and(|&child| is_later_child(parent, *child_id, child))
            {
                return None;
            }
            Some((key, *child_id))
        })
        .collect();
    repairs.reverse();
    repairs
}

/// A region also sets the parentKeys of its templates, so a later child can hold the key of an
/// earlier one.
fn is_later_child(parent: &crate::widget::Frame, child_id: u64, other: u64) -> bool {
    let mut later = parent
        .children
        .iter()
        .rev()
        .take_while(|&&id| id != child_id);
    later.any(|&id| id == other)
}

/// The thumb of a slider keeps its slot from an earlier thumb with the same written key.
fn is_thumb(widgets: &crate::widget::WidgetRegistry, key: &str, child_id: u64) -> bool {
    key == "ThumbTexture"
        && widgets
            .get(child_id)
            .is_some_and(|child| child.is_slot_texture)
}

fn direct_child_key(
    parent: &crate::widget::Frame,
    name: Option<&str>,
    child: &crate::widget::Frame,
) -> Option<String> {
    child.parent_key.clone().or_else(|| {
        // An inherited name prefix must not replace a declared binding.
        infer_parent_key_from_child_name(name, child.name.as_deref(), child.widget_type)
            .filter(|key| parent.name.is_some() || !parent.children_keys.contains_key(key))
    })
}

pub fn repair_transparent_wrapper_parent_key_aliases(
    state: &mut LuaState,
    wrapper_id: u64,
) -> LuaResult<()> {
    let aliases = collect_transparent_wrapper_aliases(state, wrapper_id)?;

    for (target_parent_id, key, child_id) in aliases {
        sync_child_to_rilua(state, target_parent_id, &key, child_id)?;
    }

    Ok(())
}

fn collect_transparent_wrapper_aliases(
    state: &mut LuaState,
    wrapper_id: u64,
) -> LuaResult<Vec<(u64, String, u64)>> {
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let Some(wrapper) = sim.widgets.get(wrapper_id) else {
        return Ok(Vec::new());
    };
    if !is_transparent_wrapper(wrapper) {
        return Ok(Vec::new());
    }
    let Some(target_parent_id) = wrapper.parent_id else {
        return Ok(Vec::new());
    };

    let target_parent_name = sim
        .widgets
        .get(target_parent_id)
        .and_then(|parent| parent.name.as_deref());
    let aliases = wrapper
        .children
        .iter()
        .flat_map(|child_id| {
            let Some(child) = sim.widgets.get(*child_id) else {
                return Vec::new();
            };
            let key = child.parent_key.clone().or_else(|| {
                infer_parent_key_from_child_name(
                    target_parent_name,
                    child.name.as_deref(),
                    child.widget_type,
                )
                .map(|key| {
                    let mut letters = key.chars();
                    letters
                        .next()
                        .into_iter()
                        .flat_map(char::to_lowercase)
                        .chain(letters)
                        .collect()
                })
            });
            key.into_iter()
                .map(|key| (target_parent_id, key, *child_id))
                .collect::<Vec<_>>()
        })
        .collect();

    Ok(aliases)
}

fn is_transparent_wrapper(frame: &crate::widget::Frame) -> bool {
    if crate::loader::helpers::private_xml_children() {
        return frame.name.is_none() && frame.parent_key.is_none();
    }
    let has_xml_name = frame
        .name
        .as_deref()
        .is_some_and(|name| !name.starts_with("__tpl_"));
    !has_xml_name && frame.parent_key.is_none()
}

pub(crate) fn is_template_wrapper(frame: &crate::widget::Frame) -> bool {
    let anonymous = if crate::loader::helpers::private_xml_children() {
        frame.anonymous_template_child
    } else {
        frame
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("__tpl_"))
    };
    anonymous && frame.parent_key.is_none()
}

fn collect_descendant_keys(sim: &crate::lua_api::SimState, parent_id: u64) -> Vec<(String, u64)> {
    let Some(parent) = sim.widgets.get(parent_id) else {
        return Vec::new();
    };
    let mut aliases = Vec::new();
    let mut stack = parent.children.clone();
    while let Some(frame_id) = stack.pop() {
        let Some(frame) = sim.widgets.get(frame_id) else {
            continue;
        };
        stack.extend(frame.children.iter().copied());
        if is_template_wrapper(frame) {
            aliases.extend(frame.children.iter().filter_map(|&id| {
                let key = sim.widgets.get(id)?.parent_key.clone()?;
                Some((key, id))
            }));
        }
    }
    aliases
}

pub fn repair_transparent_descendant_parent_key_aliases(
    state: &mut LuaState,
    parent_id: u64,
) -> LuaResult<()> {
    let aliases =
        collect_descendant_keys(&*crate::lua_api::methods::borrow_state(state)?, parent_id);
    for (key, child_id) in aliases {
        sync_child_to_rilua(state, parent_id, &key, child_id)?;
    }

    Ok(())
}

fn infer_parent_key_from_child_name(
    parent_name: Option<&str>,
    child_name: Option<&str>,
    child_type: crate::widget::WidgetType,
) -> Option<String> {
    let parent_name = parent_name?;
    let child_name = child_name?;
    let check_button_key = (child_type == crate::widget::WidgetType::CheckButton)
        .then(|| {
            ["Check", "CheckButton", "Checkbox"]
                .into_iter()
                .find(|suffix| child_name == format!("{parent_name}{suffix}"))
                .map(|_| "CheckButton".to_string())
        })
        .flatten();

    check_button_key.or_else(|| {
        child_name
            .strip_prefix(parent_name)
            .filter(|suffix| !suffix.is_empty())
            .map(str::to_string)
    })
}

pub fn fire_deferred_child_onloads(_state: &mut LuaState) -> usize {
    0
}

pub(super) fn get_size_values(size: &crate::xml::SizeXml) -> (Option<f32>, Option<f32>) {
    if size.x.is_some() || size.y.is_some() {
        (size.x, size.y)
    } else if let Some(abs) = &size.abs_dimension {
        (abs.x, abs.y)
    } else {
        (None, None)
    }
}

pub fn repair_descendant_name_aliases(state: &mut LuaState, parent_id: u64) -> LuaResult<()> {
    let aliases = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        let Some(parent) = sim.widgets.get(parent_id) else {
            return Ok(());
        };
        if parent.name.is_none() {
            return Ok(());
        }
        let mut aliases = Vec::new();
        let mut stack = parent.children.clone();
        while let Some(child_id) = stack.pop() {
            let Some(child) = sim.widgets.get(child_id) else {
                continue;
            };
            stack.extend(child.children.iter().copied());
            if child.parent_id == Some(parent_id) {
                continue;
            }
            if let Some(key) = infer_parent_key_from_child_name(
                parent.name.as_deref(),
                child.name.as_deref(),
                child.widget_type,
            ) {
                aliases.push((parent_id, lowercase_first(key), child_id));
            }
        }
        aliases
    };

    for (parent_id, key, child_id) in aliases {
        sync_child_to_rilua(state, parent_id, &key, child_id)?;
    }

    Ok(())
}

fn lowercase_first(value: String) -> String {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return value;
    };
    first.to_lowercase().chain(chars).collect()
}
