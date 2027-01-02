use super::xml_texture::emit_rgba_color_code;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::xml::{TextureXml, VectorGraphicsXml, resolve_texture_inheritance};

/// The content of the element and of its templates.
pub fn vector_graphics_content(graphics: &VectorGraphicsXml, inherits: Option<&str>) -> TextureXml {
    region_content(&vector_graphics_node(graphics, inherits))
}

/// The element as a node of a region template chain.
pub fn vector_graphics_node(graphics: &VectorGraphicsXml, inherits: Option<&str>) -> TextureXml {
    TextureXml {
        vector_file: graphics.file.clone(),
        mixin: graphics.mixin.clone(),
        key_values: graphics.key_values.clone(),
        scripts: graphics.scripts.clone(),
        animations: graphics.animations.clone(),
        inherits: inherits.map(str::to_owned),
        parent_key: graphics.parent_key.clone(),
        parent_array: graphics.parent_array.clone(),
        size: graphics.size.clone(),
        anchors: graphics.anchors.clone(),
        set_all_points: graphics.set_all_points,
        ..TextureXml::default()
    }
}

/// The resolved parts that a texture gives to a VectorGraphics: those that each region has.
/// The image, the color, `alpha`, `hidden` and `scale` do not apply (clean-room answer 484).
pub fn region_content(texture: &TextureXml) -> TextureXml {
    let resolved = resolve_texture_inheritance(texture);
    TextureXml {
        inherits: resolved.inherits,
        vector_file: resolved.vector_file,
        mixin: resolved.mixin,
        key_values: resolved.key_values,
        size: resolved.size,
        parent_links: resolved.parent_links,
        set_all_points: resolved.set_all_points,
        anchors: resolved.anchors,
        animations: resolved.animations,
        scripts: resolved.scripts,
        ..TextureXml::default()
    }
}

pub fn append_child_colors(code: &mut String, graphics: &VectorGraphicsXml) {
    if ACTIVE != ClientProfile::WowForever {
        return;
    }
    for color in &graphics.colors {
        code.push_str(&emit_rgba_color_code("tex", color, "SetVertexColor"));
    }
}
