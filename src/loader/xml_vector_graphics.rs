//! VectorGraphics creation from the common layered-region XML fields.

use super::helpers::resolve_region_name;
use super::xml_layer_batch::LayerLoadContext;
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::texture_body_code;
use crate::xml::TextureXml;
use crate::xml::VectorGraphicsXml;
use sim_loading::loader::xml_vector_graphics::append_child_colors;
pub(super) use sim_loading::loader::xml_vector_graphics::region_content;
pub(super) use sim_loading::loader::xml_vector_graphics::vector_graphics_content;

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
