//! VectorGraphics creation from the common layered-region XML fields.

use super::helpers::{emit_region_parent_refs, emit_region_size, resolve_region_name};
use super::xml_lua_args::XmlLuaArgs;
use crate::xml::VectorGraphicsXml;

pub(super) fn build_vector_graphics_lua(
    graphics: &VectorGraphicsXml,
    parent_ref: &str,
    name_parent: &str,
    layer: &str,
    args: &mut XmlLuaArgs,
) -> String {
    let parent = args.bind_frame_ref(parent_ref);
    let name = resolve_region_name(graphics.name.as_deref(), name_parent, "__vg_");
    let name = args.bind_region_name(name.as_deref());
    let layer = args.bind_string(layer);
    let inherits = args.bind_region_name(graphics.inherits.as_deref());
    let mut code = format!(
        "local parent = {parent}\nlocal vg = parent:CreateVectorGraphics({name}, {layer}, {inherits})\n"
    );
    code.push_str(&emit_region_parent_refs(
        "vg",
        graphics.parent_key.as_deref(),
        graphics.parent_array.as_deref(),
    ));
    code.push_str(&emit_region_size("vg", graphics.size.as_ref()));
    append_layout_and_visibility(&mut code, graphics, name_parent, args);
    code
}

fn append_layout_and_visibility(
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
    }
    if graphics.hidden == Some(true) {
        code.push_str("vg:Hide()\n");
    }
    if let Some(alpha) = graphics.alpha {
        code.push_str(&format!("vg:SetAlpha({alpha})\n"));
    }
}
