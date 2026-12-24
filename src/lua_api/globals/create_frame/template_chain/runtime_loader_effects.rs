use crate::loader::stack_taint::with_loader_source;
use crate::loader::xml_layer_batch::{LayerOwner, create_layer_children_batched_with_name_parent};
use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::{borrow_lua, state_handle};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

use super::runtime::NodeFrame;

/// Create the regions of one `<Layers>` section of a template node.
pub(super) fn apply_node_layers(
    state: &mut LuaState,
    node_frame: NodeFrame<'_>,
    node: &crate::xml::FrameXml,
    layers: &crate::xml::LayersXml,
    layer_source: Option<Option<&str>>,
) -> LuaResult<()> {
    let loader_env = LoaderEnv::from_parts_active(borrow_lua(state)?, state_handle(state)?, state);
    let create = || {
        create_layer_children_batched_with_name_parent(
            &loader_env,
            node,
            layers,
            node_frame.lookup_name,
            LayerOwner::Runtime(node_frame.id),
            node_frame.subst_parent,
            &mut crate::loader::LoadTiming::default(),
        )
    };
    match layer_source {
        Some(source) => with_loader_source(&loader_env, source, create),
        None => create(),
    }
    .map_err(|error| rilua::runtime_error(error.to_string()))
}

/// Name that `$parent` stands for in the regions of a frame.
pub(super) fn region_name_parent<'a>(frame_name: &'a str, name_parent: &'a str) -> &'a str {
    if crate::loader::helpers::private_xml_children() {
        name_parent
    } else {
        frame_name
    }
}

pub(super) fn create_chain_button_text(
    loader_env: &LoaderEnv,
    frame_id: u64,
    frame_name: &str,
    name_parent: &str,
    inherits: &str,
) -> LuaResult<()> {
    let name = region_name_parent(frame_name, name_parent);
    crate::loader::button::create_button_text_with_ref(
        loader_env,
        &crate::xml::FrameXml::default(),
        name,
        &format!("__frame_{frame_id}"),
        inherits,
    )
    .map_err(|error| rilua::runtime_error(error.to_string()))
}

pub(super) fn apply_loader_frame_extras(
    loader_env: &LoaderEnv,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    frame_name: &str,
    name_parent: &str,
    inherits: &str,
) -> LuaResult<()> {
    let name = region_name_parent(frame_name, name_parent);
    apply_loader_frame_button_parts(loader_env, frame, name, inherits, frame_id)?;
    apply_loader_frame_xml_extras(loader_env, frame, frame_id, name, inherits)?;
    Ok(())
}

fn apply_loader_frame_button_parts(
    loader_env: &LoaderEnv,
    frame: &crate::xml::FrameXml,
    frame_name: &str,
    inherits: &str,
    frame_id: u64,
) -> LuaResult<()> {
    use crate::loader::button::{
        apply_button_fonts_with_ref, apply_button_text_key_with_ref, create_button_text_with_ref,
    };
    use crate::loader::own_text::apply_own_text_with_ref;
    let reference = &format!("__frame_{frame_id}");
    crate::loader::button::apply_button_textures_with_ref(
        loader_env, frame, frame_name, frame_id, inherits,
    )
    .map_err(|error| rilua::runtime_error(error.to_string()))?;
    // A chain made its ButtonText with its entries; only an own child is new.
    create_button_text_with_ref(loader_env, frame, frame_name, reference, "")
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    apply_button_text_key_with_ref(loader_env, frame, reference, inherits)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    apply_button_fonts_with_ref(loader_env, frame, frame_name, reference, inherits)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    apply_own_text_with_ref(loader_env, frame, frame_name, reference, inherits)
        .map_err(|error| rilua::runtime_error(error.to_string()))
}

fn apply_loader_frame_xml_extras(
    loader_env: &LoaderEnv,
    frame: &crate::xml::FrameXml,
    frame_id: u64,
    frame_name: &str,
    inherits: &str,
) -> LuaResult<()> {
    crate::loader::xml_frame_extras::apply_animation_groups(loader_env, frame, frame_id, inherits)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    use crate::loader::xml_frame_extras::{
        apply_bar_texture, apply_bling_texture, apply_colorselect_textures, apply_thumb_texture,
        init_action_bar_tables,
    };
    apply_bling_texture(loader_env, frame, inherits, frame_id);
    apply_bar_texture(loader_env, frame, frame_name, inherits, frame_id)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    apply_thumb_texture(loader_env, frame, frame_name, inherits, frame_id)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    apply_colorselect_textures(loader_env, frame, frame_name, inherits, frame_id)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    init_action_bar_tables(loader_env, frame, &format!("__frame_{frame_id}"));
    Ok(())
}
