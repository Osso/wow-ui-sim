use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::frame_ref;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::TextureCreationOptions;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::apply_draw_layer;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::build_texture_frame;
pub(crate) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::mask_texture_for_xml;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::register_child_widget;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::register_child_with_strata;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::resolve_texture_frame_template;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::hierarchy::validate_texture_draw_layer;

use super::font_strings::resolve_child_name;
use super::shared::bind_named_region_global;
use super::shared::opt_string;
use crate::lua_api::globals::create_frame::validate_optional_child_template;

pub(crate) fn create_texture(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_region(state, None)?;
    Ok(1)
}

pub(crate) fn create_vector_graphics(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_region(state, Some("VectorGraphics"))?;
    Ok(1)
}

/// Pushes a new region with the content of its template.
fn create_texture_region(
    state: &mut LuaState,
    object_type_name: Option<&'static str>,
) -> LuaResult<()> {
    let options = read_texture_creation_options(state, object_type_name)?;
    let inherits = options.inherits.as_deref();
    let frame_template = if object_type_name == Some("VectorGraphics") {
        validate_optional_child_template(state, inherits)?;
        None
    } else {
        resolve_texture_frame_template(inherits)?
    };
    let texture = build_texture_frame(&options);
    register_texture_child(state, &options, texture, frame_template)
}

fn read_texture_creation_options(
    state: &mut LuaState,
    object_type_name: Option<&'static str>,
) -> LuaResult<TextureCreationOptions> {
    let parent_id = frame_id_from_stack(state, 1)?;
    let raw_name = Option::<String>::from_stack(state, 2)?;
    let layer = opt_string(state, 3);
    if object_type_name.is_none() {
        validate_texture_draw_layer(layer.as_deref())?;
    }
    let inherits = opt_string(state, 4);
    let sub_level = super::shared::opt_f32(state, 5).map(|number| number as i32);
    let source_location = crate::lua_api::globals::real::source_location::capture_source_location(
        state,
        object_type_name,
    )?;
    let name = resolve_child_name(state, raw_name, parent_id);

    Ok(TextureCreationOptions {
        parent_id,
        name,
        object_type_name,
        layer,
        inherits,
        sub_level,
        source_location,
    })
}

fn register_texture_child(
    state: &mut LuaState,
    options: &TextureCreationOptions,
    texture: crate::widget::Frame,
    frame_template: Option<&str>,
) -> LuaResult<()> {
    let child_id = texture.id;
    register_child_with_strata(state, options.parent_id, child_id, texture)?;
    if let Some(name) = options.name.as_deref() {
        bind_named_region_global(state, name, child_id)?;
    }
    let texture_ref = frame_ref(state, child_id)?;
    state.push(texture_ref);
    let inherits = options.inherits.as_deref();
    apply_region_template(state, options.parent_id, child_id, inherits, frame_template)
}

pub(crate) fn create_mask_texture(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_region(state, Some("MaskTexture"))?;
    Ok(1)
}

pub(crate) fn create_line(state: &mut LuaState) -> LuaResult<u32> {
    use crate::widget::{Frame, WidgetType};
    let parent_id = frame_id_from_stack(state, 1)?;
    let name_raw: Option<String> = Option::<String>::from_stack(state, 2)?;
    let layer = opt_string(state, 3);
    let inherits = opt_string(state, 4);
    let frame_template = resolve_texture_frame_template(inherits.as_deref())?;
    let name = resolve_child_name(state, name_raw, parent_id);
    let mut line = Frame::new(WidgetType::Line, name.clone(), Some(parent_id));
    apply_draw_layer(&mut line, layer);
    let child_id = line.id;
    register_child_widget(state, parent_id, child_id, line)?;
    if let Some(name) = name.as_deref() {
        bind_named_region_global(state, name, child_id)?;
    }
    let val = frame_ref(state, child_id)?;
    state.push(val);
    apply_region_template(
        state,
        parent_id,
        child_id,
        inherits.as_deref(),
        frame_template,
    )?;
    Ok(1)
}

fn apply_region_template(
    state: &mut LuaState,
    parent_id: u64,
    child_id: u64,
    inherits: Option<&str>,
    frame_template: Option<&str>,
) -> LuaResult<()> {
    if frame_template.is_some() {
        return crate::lua_api::globals::create_frame::apply_runtime_template_chain(
            state,
            child_id,
            frame_template,
            true,
        );
    }
    let Some(name) = inherits else { return Ok(()) };
    crate::loader::region_template::apply_texture_template(state, parent_id, child_id, name)
}
