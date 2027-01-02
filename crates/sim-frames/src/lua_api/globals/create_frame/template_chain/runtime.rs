use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_scripts_for_dispatch, run_script_entry_reporting,
};
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::cell::RefCell;
use std::rc::Rc;

/// The frame that receives the content of one XML node.
#[derive(Clone, Copy)]
pub struct NodeFrame<'a> {
    pub id: u64,
    /// Lua reference of the frame.
    pub lookup_name: &'a str,
    /// Name that `$parent` substitutes to in child and region names.
    pub subst_parent: &'a str,
}

type RuntimeButtonTextureSlot<'a> = (&'static str, Option<&'a crate::xml::TextureXml>);

/// A `parent` replaces the enclosing frame. One that names no frame gives an error and no parent
/// (answer 475 Q4).
pub fn find_child_parent(
    state: &LuaState,
    named_parent: Option<&str>,
    enclosing_id: u64,
) -> LuaResult<Option<u64>> {
    let Some(name) = named_parent else {
        return Ok(Some(enclosing_id));
    };
    let id = borrow_state(state)?.widgets.get_id_by_name(name);
    if id.is_none() {
        crate::loader::helpers::report_missing_parent(state, name);
    }
    Ok(id)
}

pub fn repair_runtime_direct_layer_parent_keys(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    let repairs =
        collect_runtime_direct_layer_parent_key_repairs(state, frame_id, name_parent, frame)?;
    for (parent_key, child_id) in repairs {
        crate::lua_api::globals::template::assign_parent_key(
            state,
            frame_id,
            &parent_key,
            child_id,
        )?;
    }
    Ok(())
}

pub fn repair_runtime_template_chain_layer_parent_keys(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    chain: &[std::sync::Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    for entry in chain {
        repair_runtime_direct_layer_parent_keys(state, frame_id, name_parent, &entry.frame)?;
    }
    Ok(())
}

fn collect_runtime_direct_layer_parent_key_repairs(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    frame: &crate::xml::FrameXml,
) -> LuaResult<Vec<(String, u64)>> {
    let desired = direct_layer_parent_key_children(state, frame, name_parent);
    if desired.is_empty() {
        return Ok(Vec::new());
    }

    let sim = borrow_state(state)?;
    let Some(parent) = sim.widgets.get(frame_id) else {
        return Ok(Vec::new());
    };

    let repairs = desired
        .into_iter()
        .filter(|(parent_key, _)| parent.children_keys.get(parent_key).is_none())
        .filter_map(|(parent_key, child_name)| {
            let child_id = sim
                .widgets
                .get_id_by_name(&child_name)
                .or_else(|| sole_direct_texture_child(&sim, frame_id));
            child_id.map(|child_id| (parent_key, child_id))
        })
        .collect();
    Ok(repairs)
}

fn direct_layer_parent_key_children(
    state: &mut LuaState,
    frame: &crate::xml::FrameXml,
    name_parent: &str,
) -> Vec<(String, String)> {
    let mut children = Vec::new();
    for layers in frame.layers() {
        for layer in &layers.layers {
            for element in &layer.elements {
                children.extend(direct_layer_parent_key_child(state, element, name_parent));
            }
        }
    }
    children
}

/// Each parentKey of a layer region, with the name of the region.
fn direct_layer_parent_key_child(
    state: &mut LuaState,
    element: &crate::xml::LayerElement,
    name_parent: &str,
) -> Vec<(String, String)> {
    let (name, links, prefix) = match element {
        crate::xml::LayerElement::Texture(texture)
        | crate::xml::LayerElement::Line(texture)
        | crate::xml::LayerElement::MaskTexture(texture) => {
            let resolved = crate::xml::resolve_texture_inheritance(texture);
            (&texture.name, resolved.parent_links, "__tex_")
        }
        crate::xml::LayerElement::FontString(font_string) => {
            let resolved = crate::xml::resolve_font_string_inheritance(font_string, &mut |name| {
                super::has_named_font_global(state, name)
            });
            (&font_string.name, resolved.parent_links, "__fs_")
        }
        // The layer batch publishes VectorGraphics keys; never repair them with a Texture.
        crate::xml::LayerElement::VectorGraphics(_) => return Vec::new(),
    };
    let keys: Vec<_> = links.into_iter().filter_map(|link| link.key).collect();
    if keys.is_empty() {
        return Vec::new();
    }
    let child_name =
        crate::loader::helpers::resolve_child_name(name.as_deref(), name_parent, prefix);
    let named = keys.into_iter().map(|key| (key, child_name.clone()));
    named.collect()
}

fn sole_direct_texture_child(sim: &crate::lua_api::SimState, frame_id: u64) -> Option<u64> {
    let parent = sim.widgets.get(frame_id)?;
    let mut texture_children = parent.children.iter().copied().filter(|child_id| {
        sim.widgets
            .get(*child_id)
            .is_some_and(|child| child.widget_type == WidgetType::Texture)
    });
    let first = texture_children.next()?;
    texture_children.next().is_none().then_some(first)
}

pub fn child_runtime_subst<'a>(
    frame: &crate::xml::FrameXml,
    child_name: &'a str,
    subst_parent: &'a str,
) -> &'a str {
    if frame.name.is_some() {
        child_name
    } else {
        subst_parent
    }
}

pub fn instantiate_template_child(
    state: &mut LuaState,
    parent_id: Option<u64>,
    frame: &crate::xml::FrameXml,
    widget_type_name: &str,
    child_name: &str,
) -> LuaResult<u64> {
    let widget_type = WidgetType::from_str(widget_type_name)
        .ok_or_else(|| rilua::runtime_error(format!("unknown widget type '{widget_type_name}'")))?;
    crate::lua_api::globals::create_frame::create_frame_instance(
        state,
        widget_type,
        widget_type_name,
        crate::loader::helpers::xml_frame_name(frame, child_name).map(str::to_owned),
        parent_id,
        true,
        frame.xml_id,
    )
}

/// Create the button texture slots that `frame` declares. A new slot takes
/// `slot_order` as its place among the regions of the button, and its declared
/// name: the ButtonText that follows can anchor to it.
pub fn ensure_runtime_button_texture_slots(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    frame: &crate::xml::FrameXml,
    slot_order: u64,
) -> LuaResult<()> {
    if !is_runtime_button(state, frame_id)? {
        return Ok(());
    }

    let slots = create_runtime_button_texture_slots(state, frame_id, frame, slot_order)?;
    let frame_name = super::frame_lookup_name(state, frame_id);
    let name = super::runtime_loader_effects::region_name_parent(&frame_name, name_parent);
    publish_runtime_button_texture_slots(state, frame_id, name, slots)
}

pub fn is_runtime_button(state: &LuaState, frame_id: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let is_button = sim
        .widgets
        .get(frame_id)
        .map(|widget| {
            matches!(
                widget.widget_type,
                WidgetType::Button | WidgetType::CheckButton
            )
        })
        .unwrap_or(false);
    Ok(is_button)
}

/// A button texture slot with the parentKey and the name that its XML declares.
struct CreatedSlot<'a> {
    texture_id: u64,
    alias: Option<&'a str>,
    name: Option<&'a str>,
}

fn create_runtime_button_texture_slots<'a>(
    state: &mut LuaState,
    frame_id: u64,
    frame: &'a crate::xml::FrameXml,
    slot_order: u64,
) -> LuaResult<Vec<CreatedSlot<'a>>> {
    let mut slots = Vec::new();
    let mut sim = borrow_state_mut(state)?;
    for (key, texture) in runtime_button_texture_slots(frame) {
        if let Some(texture) = texture {
            let texture_id =
                crate::lua_api::frame::methods::button_anchor_hierarchy::create_button_slot_texture(
                    &mut sim, frame_id, key,
                );
            if let Some(region) = sim.widgets.get_mut_visual(texture_id) {
                region.region_order = region.region_order.min(slot_order);
            }
            let alias = texture.parent_key.as_deref().filter(|alias| *alias != key);
            slots.push(CreatedSlot {
                texture_id,
                alias,
                name: texture.name.as_deref(),
            });
        }
    }
    Ok(slots)
}

fn runtime_button_texture_slots(frame: &crate::xml::FrameXml) -> [RuntimeButtonTextureSlot<'_>; 6] {
    [
        ("NormalTexture", frame.normal_texture()),
        ("PushedTexture", frame.pushed_texture()),
        ("HighlightTexture", frame.highlight_texture()),
        ("DisabledTexture", frame.disabled_texture()),
        ("CheckedTexture", frame.checked_texture()),
        ("DisabledCheckedTexture", frame.disabled_checked_texture()),
    ]
}

fn publish_runtime_button_texture_slots(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    slots: Vec<CreatedSlot<'_>>,
) -> LuaResult<()> {
    use crate::lua_api::frame::methods::button_anchor_hierarchy::name_slot_region;
    for slot in slots {
        if let Some(alias) = slot.alias {
            crate::lua_api::globals::template::declare_parent_key(
                state,
                frame_id,
                alias,
                slot.texture_id,
            )?;
        }
        if let Some(name) = slot.name {
            let name = name.replace("$parent", name_parent);
            name_slot_region(state, &name, slot.texture_id)?;
        }
    }
    Ok(())
}

/// Apply the layout properties of one template node, without its inherited nodes.
pub fn apply_template_node_layout(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    node: &crate::xml::FrameXml,
    name_parent: &str,
) -> LuaResult<()> {
    let apply_anchors = !state_rc.borrow().defer_xml_frame_anchors;
    apply_layout_properties(
        state,
        state_rc,
        frame_id,
        node,
        "",
        name_parent,
        apply_anchors,
    )
}

pub fn apply_layout_properties(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
    name_parent: &str,
    apply_anchors: bool,
) -> LuaResult<()> {
    use crate::lua_api::frame::methods::core_state::visibility::apply_xml_node_visibility;
    use crate::lua_api::globals::template::direct;
    direct::apply_xml_size(state_rc, frame_id, frame, inherits);
    // The chain pass already placed the points of the templates, unless the
    // loader defers the anchors. A second pass would repeat their warnings.
    let point_templates = if state_rc.borrow().defer_xml_frame_anchors {
        inherits
    } else {
        ""
    };
    if apply_anchors {
        direct::apply_xml_points(state, frame_id, frame, point_templates, name_parent)?;
    } else {
        direct::apply_node_set_all_points(&mut state_rc.borrow_mut(), frame_id, frame);
    }
    apply_xml_node_visibility(state, state_rc, frame_id, frame, inherits)?;
    direct::apply_xml_alpha(state_rc, frame_id, frame, inherits);
    direct::apply_xml_scale(state_rc, frame_id, frame, inherits);
    Ok(())
}

pub fn apply_runtime_child_input(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) {
    use crate::lua_api::globals::template::direct;
    direct::apply_xml_widget_values(state, frame_id, frame, inherits);
    direct::apply_xml_statusbar_fill(state, frame_id, frame, inherits);
    direct::apply_xml_propagate_mouse_input(state, frame_id, frame, inherits);
    direct::apply_xml_propagation_flags(state, frame_id, frame, inherits);
    direct::apply_xml_motion_scripts_while_disabled(state, frame_id, frame, inherits);
    direct::apply_xml_register_for_clicks(state, frame_id, frame, inherits);
    direct::apply_xml_clips_children(state, frame_id, frame, inherits);
    direct::apply_xml_protected(state, frame_id, frame, inherits);
}

/// Apply the level and the strata of a template child, its own after those of its templates.
pub fn apply_runtime_child_level(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) {
    use crate::lua_api::globals::template::direct;
    direct::apply_xml_frame_level(state, frame_id, frame, inherits);
    direct::apply_xml_frame_strata(state, frame_id, frame, inherits);
    normalize_edit_mode_selection_layers(state, frame_id, inherits);
}

pub fn normalize_edit_mode_selection_layers(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    inherits: &str,
) {
    if !inherits
        .split(',')
        .map(str::trim)
        .any(|name| name.starts_with("EditModeSystemSelection"))
    {
        return;
    }

    let mut sim = state.borrow_mut();
    let Some((parent_strata, parent_level)) = sim
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.parent_id)
        .and_then(|parent_id| sim.widgets.get(parent_id))
        .map(|parent| (parent.frame_strata, parent.frame_level))
    else {
        return;
    };

    if let Some(frame) = sim.widgets.get_mut_visual(frame_id) {
        frame.has_fixed_frame_strata = false;
        frame.frame_strata = parent_strata;
        frame.has_fixed_frame_level = false;
    }
    crate::lua_api::frame::inherit_strata(&mut sim.widgets, frame_id);
    sim.request_frame_level(frame_id, parent_level + 1);
}

/// An error of a script goes to the error handler and the creation goes on. VERIFIED for frame
/// scripts (request 410); INFERRED that the OnLoad of a template child is one.
pub(super) fn fire_frame_on_load(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    dispatch_creation_script(state, frame_id, "OnLoad")?;
    crate::lua_api::frame::methods::core_state::size::mark_nearest_layout_parent_dirty(
        state, frame_id,
    );
    Ok(())
}

pub(super) fn fire_frame_on_show(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let visible = borrow_state(state)?.widgets.is_ancestor_visible(frame_id);
    if !visible {
        return Ok(());
    }
    dispatch_creation_script(state, frame_id, "OnShow")
}

fn dispatch_creation_script(state: &mut LuaState, frame_id: u64, script: &str) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    let handlers = get_scripts_for_dispatch(state, frame_id, script);
    for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &[frame]);
        Ok(())
    })
}
