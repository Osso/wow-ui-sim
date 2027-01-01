use super::helpers::escape_lua_string;
use super::helpers::resolve_masked_texture_key;
use super::helpers_anim::animation_groups_code;
use super::xml_lua_args::XmlLuaArgs;
pub(super) use sim_loading::loader::xml_texture::drawing_flags_code;
pub(super) use sim_loading::loader::xml_texture::emit_desaturation_and_rotation;
use sim_loading::loader::xml_texture::emit_line_thickness;
use sim_loading::loader::xml_texture::emit_texture_visibility;
use sim_loading::loader::xml_texture::generate_mixin_code;
use sim_loading::loader::xml_texture::generate_texture_source_code;
use sim_loading::loader::xml_texture::generate_texture_visual_code;
use sim_loading::loader::xml_texture::normalize_published_texture_self_key;
pub(super) use sim_loading::loader::xml_texture::wrap_mode_arguments;
pub(super) use sim_loading::loader::xml_texture::wrap_mode_suffix;

/// Wrap modes of a texture whose declaration has no file and no atlas.
fn emit_sourceless_wrap_code(texture: &crate::xml::TextureXml, args: &mut XmlLuaArgs) -> String {
    if texture.file.is_some() || texture.atlas.is_some() {
        return String::new();
    }
    let Some(modes) = wrap_mode_arguments(texture) else {
        return String::new();
    };
    let set = args.bind_xml_wrap_modes();
    format!("\n        {set}(tex, {modes})\n        ")
}

fn emit_create_header(
    tex_name: Option<&str>,
    parent_ref_name: &str,
    create_region: &str,
    draw_layer: &str,
    sub_level: i32,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = format!(
        r#"
        local parent = {}
        local tex = {}(parent, {}, "{}")
        "#,
        args.bind_frame_ref(parent_ref_name),
        create_region,
        args.bind_region_name(tex_name),
        escape_lua_string(draw_layer)
    );
    if sub_level != 0 {
        code.push_str(&format!(
            "\n        tex:SetDrawLayer(\"{}\", {})\n        ",
            draw_layer, sub_level
        ));
    }
    code
}

/// Mask the textures that the `childKey` paths name. The `pcall` covers only
/// the lookup, which raises when a frame inside the path is missing.
fn emit_masked_textures(
    texture: &crate::xml::TextureXml,
    is_mask: bool,
    args: &mut XmlLuaArgs,
) -> String {
    let Some(masked) = texture.masked_textures.as_ref().filter(|_| is_mask) else {
        return String::new();
    };
    let mut code = String::new();
    for key in masked
        .entries
        .iter()
        .filter_map(|entry| entry.child_key.as_deref())
    {
        let path = resolve_masked_texture_key(key);
        let mask = args.bind_texture_masker();
        let key = escape_lua_string(key);
        code.push_str(&format!(
            r#"
        do
            local __found, __masked = pcall(function() return {path} end)
            {mask}(tex, __found and __masked or nil, "{key}")
        end
        "#,
        ));
    }
    code
}

/// Build the Lua code string that creates and configures a texture.
pub(super) fn build_texture_lua(
    tex_name: Option<&str>,
    texture: &crate::xml::TextureXml,
    parent_ref_name: &str,
    subst_parent_name: &str,
    draw_layer: &str,
    is_mask: bool,
    is_line: bool,
    sub_level: i32,
    args: &mut XmlLuaArgs,
) -> String {
    let create_region = args.bind_texture_creator(is_mask, is_line);
    let mut code = emit_create_header(
        tex_name,
        parent_ref_name,
        &create_region,
        draw_layer,
        sub_level,
        args,
    );
    code.push_str(&texture_body_code(
        texture,
        subst_parent_name,
        is_mask,
        is_line,
        args,
    ));
    code
}

/// The content of a texture after its creation, in the order of the client (clean-room answer
/// 477). The chunk must hold the region in `tex` and its parent in `parent`.
pub(super) fn texture_body_code(
    texture: &crate::xml::TextureXml,
    subst_parent_name: &str,
    is_mask: bool,
    is_line: bool,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = String::new();
    append_texture_properties(&mut code, texture, is_mask, is_line, args);
    code.push_str(&emit_sourceless_wrap_code(texture, args));
    if is_line {
        append_line_anchors(&mut code, texture, subst_parent_name, args);
    } else {
        append_texture_anchors(&mut code, texture, subst_parent_name, args);
    }
    append_texture_finalize(&mut code, texture, is_mask, args);
    code
}

fn append_texture_properties(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    is_mask: bool,
    is_line: bool,
    args: &mut XmlLuaArgs,
) {
    code.push_str(&args.with_helpers(generate_mixin_code(texture)));
    let key_values = texture.key_values.as_ref();
    let key_values = super::xml_frame_codegen::generate_key_values_code(key_values, "tex");
    code.push_str(&args.with_helpers(key_values));
    code.push_str(&emit_line_thickness(texture, is_line));
    code.push_str(&generate_texture_source_code(texture, is_mask));
    if let Some(scale) = texture.scale {
        code.push_str(&format!("tex:SetScale({scale})\n"));
    }
    code.push_str(&drawing_flags_code("tex", texture));
    code.push_str(&generate_texture_visual_code(texture, is_line));
}

fn append_texture_finalize(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    is_mask: bool,
    args: &mut XmlLuaArgs,
) {
    code.push_str(&emit_texture_visibility(texture));
    code.push_str(&emit_masked_textures(texture, is_mask, args));
    let animations = texture.animations.iter().flat_map(|own| &own.animations);
    code.push_str(&args.with_helpers(animation_groups_code(animations, "tex")));
    let scripts = super::helpers::region_scripts_code("tex", texture.scripts.as_slice());
    code.push_str(&args.with_helpers(scripts));
}

/// VERIFIED (clean-room 227): a layer Texture or MaskTexture without a point
/// after its XML load fills its parent, with any size, atlas or parentKey.
/// `setAllPoints="true"` is already emitted with the tiling flags.
fn append_texture_anchors(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    if let Some(anchors) = &texture.anchors {
        let anchors = normalize_published_texture_self_key(texture, anchors);
        code.push_str(&args.anchor_code(&anchors, "tex", parent_name));
    } else if texture.set_all_points != Some(true) {
        code.push_str("\n        tex:SetAllPoints(true)\n        ");
    }
}

/// VERIFIED (clean-room 157): `<Anchors>` and `setAllPoints="true"` anchor the main layout of a `<Line>`. Neither sets an end, and no
/// anchor is implied. The ends come from `<StartAnchor>` and `<EndAnchor>`.
fn append_line_anchors(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    if texture.set_all_points == Some(true) {
        let set_all_points = args.bind_line_all_points();
        code.push_str(&format!("\n        {set_all_points}(tex, true)\n        "));
    }
    if let Some(anchors) = &texture.anchors {
        let anchors = normalize_published_texture_self_key(texture, anchors);
        code.push_str(&args.line_anchor_code(&anchors, "tex", parent_name));
    }
    for (is_start, end) in [(true, &texture.start_anchor), (false, &texture.end_anchor)] {
        code.push_str(&line_end_code(is_start, end.as_ref(), parent_name, args));
    }
}

fn line_end_code(
    is_start: bool,
    end: Option<&crate::xml::AnchorXml>,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) -> String {
    let finish = args.bind_line_end();
    let Some(end) = end else {
        return format!("\n        {finish}(tex, {is_start})\n        ");
    };
    let point = end.relative_point.as_deref().or(end.point.as_deref());
    let point = args.bind_string(point.unwrap_or("TOPLEFT"));
    let (x, y) = super::helpers::resolve_anchor_offset(end);
    // A bare `$parent` is the parent, named or not.
    let relative_to = end.relative_to.as_deref().map(|name| match name {
        "$parent" => name.to_string(),
        _ => crate::lua_api::globals::create_frame::replace_parent_prefix(name, parent_name)
            .into_owned(),
    });
    let relative_to = args.bind_region_name(relative_to.as_deref());
    let relative_key = args.bind_region_name(end.relative_key.as_deref());
    format!(
        "\n        {finish}(tex, {is_start}, {point}, {x}, {y}, {relative_to}, {relative_key})\n        "
    )
}
