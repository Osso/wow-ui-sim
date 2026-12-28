use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::{
    borrow_lua, borrow_state, borrow_state_mut, frame_ref, state_handle,
};
use crate::lua_api::script_helpers::{
    ScriptDispatchHandler, for_each_dispatch_script, get_scripts_for_dispatch,
    protected_lua_pcall_state, run_script_entry,
};
use crate::widget::WidgetType;
use crate::xml::FrameChildElement;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::cell::RefCell;
use std::rc::Rc;

/// The frame that receives the content of one XML node.
#[derive(Clone, Copy)]
pub(super) struct NodeFrame<'a> {
    pub(super) id: u64,
    /// Lua reference of the frame.
    pub(super) lookup_name: &'a str,
    /// Name that `$parent` substitutes to in child and region names.
    pub(super) subst_parent: &'a str,
}

type RuntimeButtonTextureSlot<'a> = (&'static str, Option<&'a crate::xml::TextureXml>);

/// Create the regions and child frames of one node in file order, so that an
/// anchor finds only what the file declares before it. `layer_source` is the
/// declaration source for the regions of a template chain entry.
pub(super) fn create_template_node_content(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    node_frame: NodeFrame<'_>,
    node: &crate::xml::FrameXml,
    layer_source: Option<Option<&str>>,
    deferred_on_loads: &mut Vec<u64>,
) -> LuaResult<()> {
    for section in &node.children {
        match section {
            FrameChildElement::Layers(layers) => super::runtime_loader_effects::apply_node_layers(
                state,
                node_frame,
                node,
                layers,
                layer_source,
            )?,
            FrameChildElement::ScrollChild(scroll_child) => create_scroll_child_frames(
                state,
                state_rc,
                node_frame,
                scroll_child,
                deferred_on_loads,
            )?,
            other => create_section_frames(state, state_rc, node_frame, other, deferred_on_loads)?,
        }
    }
    Ok(())
}

fn create_section_frames(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    node_frame: NodeFrame<'_>,
    section: &FrameChildElement,
    deferred_on_loads: &mut Vec<u64>,
) -> LuaResult<()> {
    section.try_for_each_frame(&mut |child, tag| {
        create_template_child_frame(
            state,
            state_rc,
            node_frame.id,
            node_frame.subst_parent,
            child,
            tag,
            deferred_on_loads,
        )
        .map(drop)
    })
}

fn create_scroll_child_frames(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    node_frame: NodeFrame<'_>,
    scroll_child: &crate::xml::ScrollChildXml,
    deferred_on_loads: &mut Vec<u64>,
) -> LuaResult<()> {
    let mut registered_scroll_child = false;
    for child in &scroll_child.children {
        let Some((child_frame, child_tag)) = child.as_frame_data() else {
            continue;
        };
        let child_id = create_template_child_frame(
            state,
            state_rc,
            node_frame.id,
            node_frame.subst_parent,
            child_frame,
            child_tag,
            deferred_on_loads,
        )?;
        if !registered_scroll_child && let Some(child_id) = child_id {
            let mut sim = borrow_state_mut(state)?;
            crate::lua_api::frame::methods::widget_scroll::assign_scroll_child(
                &mut sim,
                node_frame.id,
                child_id,
                false,
            );
            registered_scroll_child = true;
        }
    }
    Ok(())
}

fn create_template_child_frame(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    parent_id: u64,
    subst_parent: &str,
    child_frame: &crate::xml::FrameXml,
    child_tag: &'static str,
    deferred_on_loads: &mut Vec<u64>,
) -> LuaResult<Option<u64>> {
    let Some((frame, widget_type_name, intrinsic)) =
        crate::loader::frame_element_to_type(child_frame, child_tag)
    else {
        return Ok(None);
    };
    let screen = borrow_state(state)?.screen_kind;
    if crate::lua_api::globals::create_frame::log_uncreatable_xml_type(widget_type_name, screen) {
        return Ok(None);
    }
    let inherited_chain = super::build_child_inherits(intrinsic, frame.inherits.as_deref());
    let child_name = super::template_child_name(frame.name.as_deref(), subst_parent);
    let child_id =
        instantiate_template_child(state, parent_id, frame, widget_type_name, &child_name)?;
    assign_child_parent_refs(state, parent_id, child_id, frame);
    apply_child_template_properties(state, child_id, frame, intrinsic, subst_parent)?;
    finalize_runtime_template_child(
        state,
        state_rc,
        parent_id,
        child_id,
        &child_name,
        subst_parent,
        frame,
        inherited_chain.as_deref(),
        deferred_on_loads,
    )?;
    Ok(Some(child_id))
}

fn finalize_runtime_template_child(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    parent_id: u64,
    child_id: u64,
    child_name: &str,
    subst_parent: &str,
    frame: &crate::xml::FrameXml,
    _inherited_chain: Option<&str>,
    deferred_on_loads: &mut Vec<u64>,
) -> LuaResult<()> {
    let child_subst = child_runtime_subst(frame, child_name, subst_parent);
    let child_ref = super::frame_lookup_name(state, child_id);
    apply_runtime_child_direct_properties(state, state_rc, child_id, frame, subst_parent)?;
    let node_frame = NodeFrame {
        id: child_id,
        lookup_name: &child_ref,
        subst_parent: child_subst,
    };
    let slot_order = crate::widget::next_region_order();
    create_template_node_content(state, state_rc, node_frame, frame, None, deferred_on_loads)?;
    ensure_runtime_button_texture_slots(state, child_id, child_subst, frame, slot_order)?;
    finish_direct_child(state, child_id, &child_ref, child_subst, frame)?;
    deferred_on_loads.push(child_id);
    publish_anonymous_wrapper_layer_keys_to_parent(state, parent_id, frame, child_subst)
}

/// Extras of the child node, then the parentKey repairs and late anchors.
fn finish_direct_child(
    state: &mut LuaState,
    child_id: u64,
    child_ref: &str,
    child_subst: &str,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    // Inherited extras were already installed by apply_runtime_template_chain.
    apply_runtime_template_loader_effects(state, child_id, child_ref, child_subst, frame, None)?;
    repair_runtime_direct_layer_parent_keys(state, child_id, child_subst, frame)?;
    crate::lua_api::globals::template::repair_direct_child_parent_keys(state, child_id)?;
    crate::lua_api::globals::template::repair_transparent_wrapper_parent_key_aliases(
        state, child_id,
    )?;
    super::reindex_runtime_template_anchors(state, child_id)
}

fn publish_anonymous_wrapper_layer_keys_to_parent(
    state: &mut LuaState,
    parent_id: u64,
    frame: &crate::xml::FrameXml,
    name_parent: &str,
) -> LuaResult<()> {
    if frame.name.is_some() || frame.parent_key.is_some() {
        return Ok(());
    }

    let repairs =
        collect_runtime_direct_layer_parent_key_repairs(state, parent_id, name_parent, frame)?;
    for (parent_key, child_id) in repairs {
        crate::lua_api::globals::template::assign_parent_key(
            state,
            parent_id,
            &parent_key,
            child_id,
        )?;
    }
    Ok(())
}

fn repair_runtime_direct_layer_parent_keys(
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

pub(super) fn repair_runtime_template_chain_layer_parent_keys(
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
    state: &LuaState,
    frame_id: u64,
    name_parent: &str,
    frame: &crate::xml::FrameXml,
) -> LuaResult<Vec<(String, u64)>> {
    let desired = direct_layer_parent_key_children(frame, name_parent);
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
    frame: &crate::xml::FrameXml,
    name_parent: &str,
) -> Vec<(String, String)> {
    let mut children = Vec::new();
    for layers in frame.layers() {
        for layer in &layers.layers {
            for element in &layer.elements {
                if let Some((parent_key, child_name)) =
                    direct_layer_parent_key_child(element, name_parent)
                {
                    children.push((parent_key, child_name));
                }
            }
        }
    }
    children
}

fn direct_layer_parent_key_child(
    element: &crate::xml::LayerElement,
    name_parent: &str,
) -> Option<(String, String)> {
    match element {
        crate::xml::LayerElement::Texture(texture)
        | crate::xml::LayerElement::Line(texture)
        | crate::xml::LayerElement::MaskTexture(texture) => {
            let resolved = crate::xml::resolve_texture_inheritance(texture);
            let parent_key = resolved.parent_key.clone()?;
            let child_name = crate::loader::helpers::resolve_child_name(
                resolved.name.as_deref(),
                name_parent,
                "__tex_",
            );
            Some((parent_key, child_name))
        }
        crate::xml::LayerElement::FontString(font_string) => {
            let parent_key = font_string.parent_key.clone()?;
            let child_name = crate::loader::helpers::resolve_child_name(
                font_string.name.as_deref(),
                name_parent,
                "__fs_",
            );
            Some((parent_key, child_name))
        }
        // The layer batch publishes VectorGraphics keys; never repair them with a Texture.
        crate::xml::LayerElement::VectorGraphics(_) => None,
    }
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

fn child_runtime_subst<'a>(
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

fn instantiate_template_child(
    state: &mut LuaState,
    parent_id: u64,
    frame: &crate::xml::FrameXml,
    widget_type_name: &str,
    child_name: &str,
) -> LuaResult<u64> {
    let widget_type = WidgetType::from_str(widget_type_name)
        .ok_or_else(|| rilua::runtime_error(format!("unknown widget type '{widget_type_name}'")))?;
    let id = crate::lua_api::globals::create_frame::create_frame_instance(
        state,
        widget_type,
        widget_type_name,
        crate::loader::helpers::xml_frame_name(frame, child_name).map(str::to_owned),
        Some(parent_id),
        true,
        frame.xml_id,
    )?;
    let mut sim = borrow_state_mut(state)?;
    register_template_identity(&mut sim, id, frame.name.is_none())
}

fn register_template_identity(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    anonymous: bool,
) -> LuaResult<u64> {
    let child = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| rilua::runtime_error("missing template child"))?;
    child.anonymous_template_child = anonymous;
    Ok(id)
}

fn assign_child_parent_refs(
    state: &mut LuaState,
    parent_id: u64,
    child_id: u64,
    frame: &crate::xml::FrameXml,
) {
    if let Some(parent_key) = super::resolve_inherited_string(frame, |t| t.parent_key.as_ref()) {
        let _ = crate::lua_api::globals::template::declare_parent_key(
            state,
            parent_id,
            &parent_key,
            child_id,
        );
    }
    // Template-inherited parentArray is applied by the runtime template chain.
    // Register only the child frame's direct parentArray here to avoid duplicates.
    if let Some(parent_array) = frame.parent_array.as_ref() {
        crate::lua_api::globals::create_frame::append_parent_array_entry(
            state,
            parent_id,
            parent_array,
            child_id,
        );
    }
}

fn apply_child_template_properties(
    state: &mut LuaState,
    child_id: u64,
    frame: &crate::xml::FrameXml,
    intrinsic: Option<&str>,
    name_parent: &str,
) -> LuaResult<()> {
    let inherited_chain = super::build_child_inherits(intrinsic, frame.inherits.as_deref());
    if let Some(chain) = inherited_chain.as_deref() {
        super::apply_child_template_chain(state, child_id, chain, name_parent)?;
    }
    if let Some(intrinsic) = intrinsic {
        crate::lua_api::globals::template::set_intrinsic(state, child_id, intrinsic)?;
    }
    apply_child_node_data(state, child_id, frame)?;
    if let Some(scripts) = frame.scripts_merged() {
        super::apply_template_scripts(state, child_id, &scripts)?;
    }
    Ok(())
}

/// Apply the data of a template child's own node, before its scripts.
fn apply_child_node_data(
    state: &mut LuaState,
    child_id: u64,
    frame: &crate::xml::FrameXml,
) -> LuaResult<()> {
    crate::lua_api::frame::methods::forbidden_aspects::apply_xml_forbidden_aspects(
        state, child_id, frame,
    )?;
    super::apply_template_partition_marker(state, child_id, frame);
    crate::lua_api::globals::create_frame::apply_frame_mixins(
        state,
        child_id,
        frame.combined_mixin().as_deref(),
    )?;
    super::apply_block_mixins(state, child_id, frame.mixins())?;
    super::apply_template_key_values(state, child_id, frame.all_key_values());
    super::attributes::apply_xml_attributes(state, child_id, frame)?;
    crate::lua_api::globals::template::direct::apply_node_flags(
        &mut *borrow_state_mut(state)?,
        child_id,
        frame,
    );
    Ok(())
}

/// Create the ButtonText region of a template chain.
pub(super) fn create_chain_button_text(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    chain: &[std::sync::Arc<crate::xml::TemplateEntry>],
) -> LuaResult<()> {
    let frame_name = super::frame_lookup_name(state, frame_id);
    let inherits: Vec<&str> = chain.iter().map(|entry| entry.name.as_str()).collect();
    let loader_env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    super::runtime_loader_effects::create_chain_button_text(
        &loader_env,
        frame_id,
        &frame_name,
        name_parent,
        &inherits.join(","),
    )
}

pub(super) fn apply_runtime_template_loader_effects(
    state: &mut LuaState,
    frame_id: u64,
    frame_name: &str,
    name_parent: &str,
    frame: &crate::xml::FrameXml,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let loader_env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    let inherits = inherits.unwrap_or("");
    super::runtime_loader_effects::apply_loader_frame_extras(
        &loader_env,
        frame,
        frame_id,
        frame_name,
        name_parent,
        inherits,
    )
}

/// Create the button texture slots that `frame` declares. A new slot takes
/// `slot_order` as its place among the regions of the button, and its declared
/// name: the ButtonText that follows can anchor to it.
pub(super) fn ensure_runtime_button_texture_slots(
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

/// Apply the state texture elements of one template node to the slots made for it.
pub(super) fn apply_template_button_textures(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    node: &crate::xml::FrameXml,
) -> LuaResult<()> {
    if !is_runtime_button(state, frame_id)? {
        return Ok(());
    }
    let frame_name = super::frame_lookup_name(state, frame_id);
    let name = super::runtime_loader_effects::region_name_parent(&frame_name, name_parent);
    let loader_env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    crate::loader::button::apply_button_textures_with_ref(&loader_env, node, name, frame_id)
        .map_err(|error| rilua::runtime_error(error.to_string()))
}

fn is_runtime_button(state: &LuaState, frame_id: u64) -> LuaResult<bool> {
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
            if let Some(alias) = alias {
                add_runtime_button_texture_alias(&mut sim, frame_id, alias, texture_id);
            }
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

fn add_runtime_button_texture_alias(
    sim: &mut crate::lua_api::SimState,
    frame_id: u64,
    parent_key: &str,
    texture_id: u64,
) {
    if let Some(button) = sim.widgets.get_mut_visual(frame_id) {
        button
            .children_keys
            .insert(parent_key.to_string(), texture_id);
    }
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
pub(super) fn apply_template_node_layout(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    node: &crate::xml::FrameXml,
    name_parent: &str,
    positions_frame: bool,
) -> LuaResult<()> {
    let apply_anchors = positions_frame && !state_rc.borrow().defer_xml_frame_anchors;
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

/// Apply the other template properties. Some of them combine values of several nodes.
pub(super) fn apply_template_widget_properties(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    inherits: &str,
) {
    apply_widget_properties(state, frame_id, &crate::xml::FrameXml::default(), inherits);
}

fn apply_runtime_child_direct_properties(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    name_parent: &str,
) -> LuaResult<()> {
    let inherits = frame.inherits.as_deref().unwrap_or("");
    apply_layout_properties(
        state,
        state_rc,
        frame_id,
        frame,
        inherits,
        name_parent,
        true,
    )?;
    apply_widget_properties(state_rc, frame_id, frame, inherits);
    Ok(())
}

fn apply_layout_properties(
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
    direct::apply_xml_set_all_points(state_rc, frame_id, frame, point_templates);
    if apply_anchors {
        direct::apply_xml_anchors(state_rc, frame_id, frame, point_templates, name_parent);
    }
    apply_xml_node_visibility(state, state_rc, frame_id, frame, inherits)?;
    direct::apply_xml_alpha(state_rc, frame_id, frame, inherits);
    direct::apply_xml_scale(state_rc, frame_id, frame, inherits);
    Ok(())
}

fn apply_widget_properties(
    state: &Rc<RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    frame: &crate::xml::FrameXml,
    inherits: &str,
) {
    use crate::lua_api::globals::template::direct;
    direct::apply_xml_editbox_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_text_insets(state, frame_id, frame, inherits);
    #[cfg(feature = "client-wrath")]
    crate::wrath::backdrop::apply_xml_backdrop(state, frame_id, frame, inherits);
    direct::apply_xml_message_frame_attributes(state, frame_id, frame, inherits);
    direct::apply_xml_orientation(state, frame_id, frame, inherits);
    apply_runtime_child_input_and_layers(state, frame_id, frame, inherits);
}

fn apply_runtime_child_input_and_layers(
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
    direct::apply_xml_frame_level(state, frame_id, frame, inherits);
    direct::apply_xml_frame_strata(state, frame_id, frame, inherits);
    normalize_edit_mode_selection_layers(state, frame_id, inherits);
    direct::apply_xml_protected(state, frame_id, frame, inherits);
}

fn normalize_edit_mode_selection_layers(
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
        frame.frame_level = frame.level_under(parent_level);
    }
    crate::lua_api::frame::methods::methods_hierarchy::recalculate_strata_level_pub(
        &mut sim.widgets,
        frame_id,
    );
}

pub(super) fn fire_frame_on_load(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    dispatch_frame_on_load(state, frame_id, false)
}

pub(super) fn fire_frame_on_show(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let visible = {
        let sim = borrow_state(state)?;
        sim.widgets.is_ancestor_visible(frame_id)
    };
    if !visible {
        return Ok(());
    }
    let frame = frame_ref(state, frame_id)?;
    let handlers = get_scripts_for_dispatch(state, frame_id, "OnShow");
    for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        if let Err(error) = call_handler_with_frame(state, handler, frame) {
            crate::lua_api::script_helpers::call_error_handler_state(state, &error.to_string());
        }
        Ok(())
    })
}

pub(super) fn fire_frame_on_load_reporting_errors(
    state: &mut LuaState,
    frame_id: u64,
) -> LuaResult<()> {
    dispatch_frame_on_load(state, frame_id, true)
}

fn dispatch_frame_on_load(
    state: &mut LuaState,
    frame_id: u64,
    report_errors_and_continue: bool,
) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    let handlers = get_scripts_for_dispatch(state, frame_id, "OnLoad");
    for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        match call_handler_with_frame(state, handler, frame) {
            Err(error) if report_errors_and_continue => {
                crate::lua_api::script_helpers::call_error_handler_state(state, &error.to_string());
                Ok(())
            }
            result => result,
        }
    })?;
    crate::lua_api::frame::methods::core_state::size::mark_nearest_layout_parent_dirty(
        state, frame_id,
    );
    Ok(())
}

fn call_handler_with_frame(
    state: &mut LuaState,
    handler: &ScriptDispatchHandler,
    frame: Val,
) -> LuaResult<()> {
    run_script_entry(state, handler, &[frame], protected_lua_pcall_state)
        .map(|_| ())
        .map_err(rilua::runtime_error)
}
