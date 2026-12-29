//! VectorGraphics creation from the common layered-region XML fields.

use super::helpers::resolve_region_name;
use super::xml_layer_batch::LayerLoadContext;
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::{emit_rgba_color_code, texture_body_code};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::xml::{TextureXml, VectorGraphicsXml, resolve_texture_inheritance};

pub(super) fn build_vector_graphics_lua(
    graphics: &VectorGraphicsXml,
    context: &LayerLoadContext<'_, '_>,
    layer: &str,
    sub_level: i32,
    content: &TextureXml,
    args: &mut XmlLuaArgs,
) -> String {
    let parent = args.bind_frame_ref(context.parent_ref);
    let name = resolve_region_name(graphics.name.as_deref(), context.name_parent, "__vg_");
    let name = args.bind_region_name(name.as_deref());
    let layer = args.bind_string(layer);
    let sub_level = sub_level.clamp(-8, 7);
    let create = args.bind_vector_graphics_creator();
    let mut code = format!(
        "local parent = {parent}\nlocal tex = {create}(parent, {name}, {layer}, nil, {sub_level})\n"
    );
    append_child_colors(&mut code, graphics);
    let body = texture_body_code(content, context.name_parent, false, false, args);
    code.push_str(&body);
    code
}

/// The content of the element and of its texture templates.
pub(super) fn vector_graphics_content(
    graphics: &VectorGraphicsXml,
    inherits: Option<&str>,
) -> TextureXml {
    region_content(&TextureXml {
        inherits: inherits.map(str::to_owned),
        parent_key: graphics.parent_key.clone(),
        parent_array: graphics.parent_array.clone(),
        size: graphics.size.clone(),
        anchors: graphics.anchors.clone(),
        set_all_points: graphics.set_all_points,
        ..TextureXml::default()
    })
}

/// The resolved parts that a texture gives to a VectorGraphics: those that each region has.
/// `alpha` and `hidden` do not apply (clean-room answer 46, part a); that the image and the color
/// of a texture template do not apply is INFERRED.
pub(super) fn region_content(texture: &TextureXml) -> TextureXml {
    let resolved = resolve_texture_inheritance(texture);
    TextureXml {
        inherits: resolved.inherits,
        mixin: resolved.mixin,
        key_values: resolved.key_values,
        scale: resolved.scale,
        size: resolved.size,
        parent_links: resolved.parent_links,
        set_all_points: resolved.set_all_points,
        anchors: resolved.anchors,
        animations: resolved.animations,
        scripts: resolved.scripts,
        ..TextureXml::default()
    }
}

fn append_child_colors(code: &mut String, graphics: &VectorGraphicsXml) {
    if ACTIVE != ClientProfile::WowForever {
        return;
    }
    for color in &graphics.colors {
        code.push_str(&emit_rgba_color_code("tex", color, "SetVertexColor"));
    }
}
