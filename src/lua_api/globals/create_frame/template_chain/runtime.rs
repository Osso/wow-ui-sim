use crate::lua_api::LoaderEnv;
use crate::lua_api::globals::create_frame::log_uncreatable_xml_type;
use crate::lua_api::globals::create_frame::warn_missing_templates;
use crate::lua_api::globals::real::source_location::record_element_line;
use crate::lua_api::methods::borrow_lua;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::state_handle;
use crate::xml::FrameChildElement;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::runtime::NodeFrame;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::apply_layout_properties;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::apply_runtime_child_input;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::apply_runtime_child_level;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::runtime::apply_template_node_layout;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::child_runtime_subst;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::runtime::ensure_runtime_button_texture_slots;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::find_child_parent;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::instantiate_template_child;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::is_runtime_button;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::runtime::normalize_edit_mode_selection_layers;
use sim_frames::lua_api::globals::create_frame::template_chain::runtime::repair_runtime_direct_layer_parent_keys;
pub(super) use sim_frames::lua_api::globals::create_frame::template_chain::runtime::repair_runtime_template_chain_layer_parent_keys;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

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
    let screen = borrow_state(state)?.screen_kind;
    let Some((frame, widget_type_name, intrinsic)) =
        crate::loader::frame_element_to_type(child_frame, child_tag)
            .filter(|(_, name, _)| !log_uncreatable_xml_type(name, screen))
    else {
        return Ok(None);
    };
    let own_list = super::build_child_inherits(intrinsic, frame.inherits.as_deref());
    let mut frame = Cow::Borrowed(frame);
    if let Some(list) = super::list_without_templates_in_use(state, own_list.as_deref())? {
        frame.to_mut().inherits = Some(list);
    }
    let frame = &*frame;
    let named_parent = crate::xml::resolve_frame_parent(frame);
    let subst_parent = named_parent.as_deref().unwrap_or(subst_parent);
    let creation_parent = find_child_parent(state, named_parent.as_deref(), parent_id)?;
    let child_name = super::template_child_name(frame.name.as_deref(), subst_parent);
    let child_id =
        instantiate_template_child(state, creation_parent, frame, widget_type_name, &child_name)?;
    record_element_line(&mut *borrow_state_mut(state)?, child_id, frame);
    let prefix = frame.inherited_node_prefix.as_deref();
    warn_missing_templates(state, frame.inherits.as_deref(), prefix);
    apply_child_template_properties(state, child_id, frame, intrinsic, subst_parent)?;
    finalize_runtime_template_child(
        state,
        state_rc,
        child_id,
        &child_name,
        subst_parent,
        frame,
        deferred_on_loads,
    )?;
    Ok(Some(child_id))
}

fn finalize_runtime_template_child(
    state: &mut LuaState,
    state_rc: &Rc<RefCell<crate::lua_api::SimState>>,
    child_id: u64,
    child_name: &str,
    subst_parent: &str,
    frame: &crate::xml::FrameXml,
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
    Ok(())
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
    super::reindex_runtime_template_anchors(state, child_id)
}

fn apply_child_template_properties(
    state: &mut LuaState,
    child_id: u64,
    frame: &crate::xml::FrameXml,
    intrinsic: Option<&str>,
    name_parent: &str,
) -> LuaResult<()> {
    let inherited_chain = super::build_child_inherits(intrinsic, frame.inherits.as_deref());
    let chain = inherited_chain.as_deref();
    super::apply_child_template_chain(state, child_id, frame, chain, name_parent)?;
    if let Some(intrinsic) = intrinsic {
        crate::lua_api::globals::template::set_intrinsic(state, child_id, intrinsic)?;
    }
    super::attributes::apply_xml_attributes(state, child_id, frame)?;
    crate::lua_api::globals::template::direct::apply_node_flags(
        &mut *borrow_state_mut(state)?,
        child_id,
        frame,
    );
    if let Some(scripts) = frame.scripts_merged() {
        super::apply_template_scripts(state, child_id, &scripts)?;
    }
    Ok(())
}

/// Create the ButtonText region of a template chain.
pub(super) fn create_chain_button_text(
    state: &mut LuaState,
    frame_id: u64,
    name_parent: &str,
    inherits: &str,
) -> LuaResult<()> {
    let frame_name = super::frame_lookup_name(state, frame_id);
    let loader_env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    super::runtime_loader_effects::create_chain_button_text(
        &loader_env,
        frame_id,
        &frame_name,
        name_parent,
        inherits,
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
    apply_runtime_child_level(state_rc, frame_id, frame, inherits);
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
    apply_runtime_child_input(state, frame_id, frame, inherits);
}
