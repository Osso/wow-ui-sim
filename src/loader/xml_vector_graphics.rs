//! VectorGraphics creation from the common layered-region XML fields.

use super::helpers::{emit_region_parent_refs, emit_region_size, resolve_region_name};
use super::xml_layer_batch::LayerLoadContext;
use super::xml_lua_args::XmlLuaArgs;
use super::xml_texture::emit_rgba_color_code;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::xml::VectorGraphicsXml;

pub(super) fn build_vector_graphics_lua(
    graphics: &VectorGraphicsXml,
    context: &LayerLoadContext<'_, '_>,
    layer: &str,
    sub_level: i32,
    inherits: Option<&str>,
    args: &mut XmlLuaArgs,
) -> String {
    let parent = args.bind_frame_ref(context.parent_ref);
    let name = resolve_region_name(graphics.name.as_deref(), context.name_parent, "__vg_");
    let name = args.bind_region_name(name.as_deref());
    let layer = args.bind_string(layer);
    let inherits = args.bind_region_name(inherits);
    let sub_level = sub_level.clamp(-8, 7);
    let create = args.bind_vector_graphics_creator();
    let mut code = format!(
        "local parent = {parent}\nlocal vg = {create}(parent, {name}, {layer}, {inherits}, {sub_level})\n"
    );
    code.push_str(&emit_region_parent_refs(
        "vg",
        graphics.parent_key.as_deref(),
        graphics.parent_array.as_deref(),
    ));
    code.push_str(&emit_region_size("vg", graphics.size.as_ref()));
    append_layout(&mut code, graphics, context.name_parent, args);
    append_child_colors(&mut code, graphics);
    code
}

fn append_layout(
    code: &mut String,
    graphics: &VectorGraphicsXml,
    name_parent: &str,
    args: &mut XmlLuaArgs,
) {
    if graphics.set_all_points == Some(true) {
        code.push_str("vg:SetAllPoints()\n");
    }
    if let Some(anchors) = &graphics.anchors {
        code.push_str(&args.anchor_code(anchors, "vg", name_parent));
    } else if graphics.set_all_points != Some(true) {
        code.push_str("if vg:GetNumPoints() == 0 then vg:SetAllPoints(true) end\n");
    }
}

fn append_child_colors(code: &mut String, graphics: &VectorGraphicsXml) {
    if ACTIVE != ClientProfile::WowForever {
        return;
    }
    for color in &graphics.colors {
        code.push_str(&emit_rgba_color_code("vg", color, "SetVertexColor"));
    }
}
