//! Texture creation from XML definitions.

use crate::lua_api::LoaderEnv;
use crate::xml::collect_texture_mixins;

use super::helpers::{
    emit_region_parent_refs, emit_region_size, escape_lua_string, resolve_masked_texture_key,
};
use super::helpers_anim::generate_animation_group_code;
use super::xml_color::{lua_channels, lua_color_name};
use super::xml_lua_args::XmlLuaArgs;
use std::borrow::Cow;

/// The text that follows the source argument of `SetTexture` or `SetAtlas` when
/// the XML states wrap modes. `skipped` holds the arguments before them.
pub(super) fn wrap_mode_suffix(texture: &crate::xml::TextureXml, skipped: &str) -> String {
    wrap_mode_arguments(texture).map_or_else(String::new, |modes| format!(", {skipped}{modes}"))
}

/// The Lua arguments `horizontal, vertical` of the XML wrap modes.
pub(super) fn wrap_mode_arguments(texture: &crate::xml::TextureXml) -> Option<String> {
    let modes = texture.xml_wrap_modes();
    modes.iter().any(Option::is_some).then(|| {
        modes
            .map(|mode| {
                mode.map_or_else(|| "nil".into(), |m| format!("\"{}\"", escape_lua_string(m)))
            })
            .join(", ")
    })
}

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

fn emit_file_code(texture: &crate::xml::TextureXml) -> String {
    if let Some(file) = &texture.file {
        return format!(
            r#"
        tex:SetTexture("{}"{})
        "#,
            escape_lua_string(file),
            wrap_mode_suffix(texture, "")
        );
    }
    String::new()
}

fn emit_atlas_code(texture: &crate::xml::TextureXml, is_mask: bool) -> String {
    if let Some(atlas) = &texture.atlas {
        let use_atlas_size = texture
            .use_atlas_size
            .unwrap_or_else(|| is_mask || unsized_texture_has_free_axis(texture));
        return format!(
            r#"
        tex:SetAtlas("{}", {}{})
        "#,
            escape_lua_string(atlas),
            use_atlas_size,
            wrap_mode_suffix(texture, "nil, nil, ")
        );
    }
    String::new()
}

fn emit_tex_coords_code(texture: &crate::xml::TextureXml) -> String {
    if let Some(tc) = &texture.tex_coords {
        let left = tc.left.unwrap_or(0.0);
        let right = tc.right.unwrap_or(1.0);
        let top = tc.top.unwrap_or(0.0);
        let bottom = tc.bottom.unwrap_or(1.0);
        return format!(
            r#"
        tex:SetTexCoord({}, {}, {}, {})
        "#,
            left, right, top, bottom
        );
    }
    String::new()
}

fn emit_radial_progress_code(texture: &crate::xml::TextureXml) -> String {
    let bar = texture.radial_progress_bar.as_ref();
    let Some(bar) = bar.filter(|_| cfg!(feature = "retail-12-1-0")) else {
        return String::new();
    };
    // The element without an attribute turns the radial drawing on too.
    let mut code = String::from("\n        tex:SetVisualRadialProgressBarMode()\n");
    for (method, value) in [
        ("Percent", bar.bar_fill_percent),
        ("StartOffset", bar.start_offset),
        ("EndOffset", bar.end_offset),
        ("Feather", bar.feather),
    ] {
        if let Some(value) = value {
            code.push_str(&format!(
                "        tex:SetRadialProgressBar{method}({value})\n"
            ));
        }
    }
    if let Some(reverse) = bar.reverse {
        code.push_str(&format!(
            "        tex:SetRadialProgressBarReverse({reverse})\n"
        ));
    }
    code
}

fn emit_mask_code(texture: &crate::xml::TextureXml) -> String {
    let Some(mask) = &texture.mask else {
        return String::new();
    };
    format!(
        "\n        tex:SetMask(\"{}\")\n        ",
        escape_lua_string(mask)
    )
}

/// Generate Lua code for texture source (file or atlas) and size.
///
/// `is_mask`: MaskTextures default to `useAtlasSize=true` when not explicit,
/// matching WoW behavior where masks auto-size from their atlas.  This matters
/// because the mask frame must be larger than the icon so the icon samples only
/// the opaque center of the mask texture.
fn generate_texture_source_code(texture: &crate::xml::TextureXml, is_mask: bool) -> String {
    let mut code = String::new();
    code.push_str(&emit_file_code(texture));
    code.push_str(&emit_atlas_code(texture, is_mask));
    code.push_str(&emit_tex_coords_code(texture));
    code.push_str(&emit_radial_progress_code(texture));
    // After the coordinates: SetTexCoord refuses a texture with an own mask.
    code.push_str(&emit_mask_code(texture));
    code.push_str(&emit_region_size("tex", texture.size.as_ref()));
    code.push_str(&intrinsic_file_size_code(texture));
    code
}

fn unsized_texture_has_free_axis(texture: &crate::xml::TextureXml) -> bool {
    texture.size.is_none()
        && texture.set_all_points != Some(true)
        && texture.anchors.as_ref().is_some_and(|anchors| {
            let (width, height) = intrinsic_texture_axes(anchors);
            width || height
        })
}

fn intrinsic_file_size_code(texture: &crate::xml::TextureXml) -> String {
    if texture.file.is_none()
        || texture.atlas.is_some()
        || texture.size.is_some()
        || texture.set_all_points == Some(true)
    {
        return String::new();
    }
    // Without authored anchors the loader supplies SetAllPoints.
    let Some(anchors) = &texture.anchors else {
        return String::new();
    };
    let set_size = match intrinsic_texture_axes(anchors) {
        (true, true) => "tex:SetSize(width, height)",
        (true, false) => "tex:SetWidth(width)",
        (false, true) => "tex:SetHeight(height)",
        (false, false) => return String::new(),
    };
    format!(
        r#"
        do
            local __registry = GetGlobalEnvironment().debug.getregistry()
            local width, height = __registry["__wow_texture_file_size"](tex)
            {set_size}
        end
        "#
    )
}

fn intrinsic_texture_axes(anchors: &crate::xml::AnchorsXml) -> (bool, bool) {
    use crate::widget::AnchorPoint;
    let mut points = anchors
        .anchors
        .iter()
        .filter_map(|anchor| AnchorPoint::from_str(anchor.point.as_deref().unwrap_or("TOPLEFT")));
    let Some(first) = points.next() else {
        return (true, true);
    };
    // Canonical point order is the three columns of each of the three rows.
    points.fold((true, true), |(width, height), point| {
        (
            width && point.horizontal_factor() == first.horizontal_factor(),
            height && point.sort_key() / 3 == first.sort_key() / 3,
        )
    })
}

pub(super) fn texture_color_method(texture: &crate::xml::TextureXml) -> &'static str {
    if texture.file.is_some() || texture.atlas.is_some() {
        "SetVertexColor"
    } else {
        "SetColorTexture"
    }
}

fn emit_named_color_code(name: &str, color_method: &str) -> String {
    format!(
        r#"
        do
            local c = {name}
            if c then
                tex:{color_method}(c:GetRGBA())
            end
        end
        "#,
        name = name,
        color_method = color_method
    )
}

pub(super) fn emit_rgba_color_code(
    target: &str,
    color: &crate::xml::ColorXml,
    color_method: &str,
) -> String {
    format!(
        r#"
        {target}:{color_method}({})
        "#,
        lua_channels(color, 1.0).join(", ")
    )
}

fn emit_color_code(texture: &crate::xml::TextureXml) -> String {
    let Some(color) = &texture.color else {
        return String::new();
    };
    let color_method = texture_color_method(texture);

    if let Some(name) = lua_color_name(color) {
        emit_named_color_code(name, color_method)
    } else {
        emit_rgba_color_code("tex", color, color_method)
    }
}

fn emit_gradient_code(texture: &crate::xml::TextureXml) -> String {
    let Some(gradient) = &texture.gradient else {
        return String::new();
    };
    let orientation = gradient.orientation.as_deref().unwrap_or("VERTICAL");
    format!(
        r#"
        tex:SetGradient("{}", {}, {})
        "#,
        escape_lua_string(orientation),
        gradient_stop(gradient.min_color.as_ref()),
        gradient_stop(gradient.max_color.as_ref()),
    )
}

/// One end of a `<Gradient>`; an absent element is white.
fn gradient_stop(color: Option<&crate::xml::ColorXml>) -> String {
    let [r, g, b, a] = color.map_or_else(
        || ["1", "1", "1", "1"].map(String::from),
        |color| lua_channels(color, 1.0),
    );
    format!("{{ r = {r}, g = {g}, b = {b}, a = {a} }}")
}

fn emit_tiling_flags_code(texture: &crate::xml::TextureXml, is_line: bool) -> String {
    let mut code = String::new();
    if texture.wants_horiz_tile() {
        code.push_str("\n        tex:SetHorizTile(true)\n        ");
    }
    if texture.wants_vert_tile() {
        code.push_str("\n        tex:SetVertTile(true)\n        ");
    }
    // A Line takes it with its anchors.
    if texture.set_all_points == Some(true) && !is_line {
        code.push_str("\n        tex:SetAllPoints(true)\n        ");
    }
    code
}

/// Generate Lua code for texture visual properties (color, tiling, parentKey).
fn generate_texture_visual_code(texture: &crate::xml::TextureXml, is_line: bool) -> String {
    let mut code = String::new();
    code.push_str(&emit_color_code(texture));
    code.push_str(&emit_gradient_code(texture));
    code.push_str(&emit_tiling_flags_code(texture, is_line));
    code.push_str(&emit_region_parent_refs(
        "tex",
        texture.parent_key.as_deref(),
        texture.parent_array.as_deref(),
    ));
    code
}

/// Generate the copies of the texture mixins (from inherits and direct mixin attr).
fn generate_mixin_code(texture: &crate::xml::TextureXml) -> String {
    let mixins = collect_texture_mixins(texture);
    if mixins.is_empty() {
        return String::new();
    }
    let mut code = String::new();
    let inherited = collect_texture_mixins(&crate::xml::TextureXml {
        mixin: None,
        ..texture.clone()
    });
    for m in &mixins {
        code.push_str(&super::helpers::region_mixin_code(
            "tex",
            m,
            inherited.contains(m),
        ));
    }
    code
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

fn emit_line_thickness(texture: &crate::xml::TextureXml, is_line: bool) -> String {
    if is_line {
        if let Some(t) = texture.thickness {
            return format!("\n        tex:SetThickness({})\n        ", t);
        }
    }
    String::new()
}

/// The `desaturated` and `rotation` attributes of the texture in the Lua variable `var`.
pub(super) fn emit_desaturation_and_rotation(
    var: &str,
    texture: &crate::xml::TextureXml,
) -> String {
    let mut code = String::new();
    if let Some(desaturated) = texture.desaturated {
        code.push_str(&format!(
            "\n        {var}:SetDesaturated({desaturated})\n        "
        ));
    }
    if let Some(degrees) = texture.rotation {
        let radians = degrees.to_radians();
        code.push_str(&format!("\n        {var}:SetRotation({radians})\n        "));
    }
    code
}

fn emit_texture_visibility(texture: &crate::xml::TextureXml) -> String {
    let mut code = emit_desaturation_and_rotation("tex", texture);
    if texture.hidden == Some(true) {
        code.push_str("\n        tex:Hide()\n        ");
    }
    if let Some(a) = texture.alpha {
        code.push_str(&format!("\n        tex:SetAlpha({})\n        ", a));
    }
    if let Some(mode) = texture.effective_blend_mode() {
        code.push_str(&format!(
            "\n        tex:SetBlendMode(\"{}\")\n        ",
            mode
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
    append_texture_properties(&mut code, texture, is_mask, is_line);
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
) {
    code.push_str(&generate_mixin_code(texture));
    code.push_str(&emit_line_thickness(texture, is_line));
    code.push_str(&generate_texture_source_code(texture, is_mask));
    if let Some(scale) = texture.scale {
        code.push_str(&format!("tex:SetScale({scale})\n"));
    }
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
    code.push_str(&super::xml_frame_codegen::generate_key_values_code(
        texture.key_values.as_ref(),
        "tex",
    ));
    if let Some(scripts) = &texture.scripts {
        code.push_str(&super::helpers::generate_scripts_code_for_target(
            "tex", scripts,
        ));
        if !scripts.on_load.is_empty() {
            code.push_str(IMMEDIATE_TEXTURE_ONLOAD_LUA);
        }
    }
}

const IMMEDIATE_TEXTURE_ONLOAD_LUA: &str = r#"
        do
            local __onload = tex:GetScript("OnLoad")
            if __onload then
                local __ok, __err = pcall(__onload, tex)
                if not __ok then
                    local __report = GetGlobalEnvironment().debug.getregistry()["__report_script_error"]
                    if __report then
                        __report("[OnLoad] " .. tostring(tex.GetName and tex:GetName() or "?") .. ": " .. tostring(__err))
                    else
                        error(__err)
                    end
                end
            end
        end
        "#;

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

/// VERIFIED (clean-room 157): `<Anchors>`, or `setAllPoints="true"` without
/// them, anchor the main layout of a `<Line>`. Neither sets an end, and no
/// anchor is implied. The ends come from `<StartAnchor>` and `<EndAnchor>`.
fn append_line_anchors(
    code: &mut String,
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    if let Some(anchors) = &texture.anchors {
        let anchors = normalize_published_texture_self_key(texture, anchors);
        code.push_str(&args.line_anchor_code(&anchors, "tex", parent_name));
    } else if texture.set_all_points == Some(true) {
        let set_all_points = args.bind_line_all_points();
        code.push_str(&format!("\n        {set_all_points}(tex, true)\n        "));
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

/// Own parentKey is published immediately before these anchors are emitted.
/// Only that direct self-key becomes parent-relative; sibling/missing keys stay unchanged.
fn normalize_published_texture_self_key<'a>(
    texture: &crate::xml::TextureXml,
    anchors: &'a crate::xml::AnchorsXml,
) -> Cow<'a, crate::xml::AnchorsXml> {
    let Some(parent_key) = texture.parent_key.as_deref() else {
        return Cow::Borrowed(anchors);
    };
    if parent_key.contains('.') {
        return Cow::Borrowed(anchors);
    }
    let self_key = format!("$parent.{parent_key}");
    let is_self_key =
        |anchor: &crate::xml::AnchorXml| anchor.relative_key.as_deref() == Some(self_key.as_str());
    if !anchors.anchors.iter().any(is_self_key) {
        return Cow::Borrowed(anchors);
    }
    let mut normalized = anchors.clone();
    for anchor in &mut normalized.anchors {
        if is_self_key(anchor) {
            anchor.relative_key = None;
            anchor.relative_to = Some("$parent".into());
        }
    }
    Cow::Owned(normalized)
}

/// Process animation groups on a texture created from XML.
pub(super) fn apply_texture_animations_xml(
    env: &LoaderEnv<'_>,
    texture: &crate::xml::TextureXml,
    id: u64,
) {
    let Some(anims) = &texture.animations else {
        return;
    };
    let mut args = XmlLuaArgs::default();
    let mut anim_code = format!("local frame = {}\n", args.bind_frame_id(id));
    for anim_group_xml in &anims.animations {
        if anim_group_xml.is_virtual == Some(true) {
            if let Some(ref name) = anim_group_xml.name {
                crate::xml::register_anim_group_template(name, anim_group_xml.clone());
            }
            continue;
        }
        anim_code.push_str(&generate_animation_group_code(anim_group_xml, "frame"));
    }
    if let Err(error) = env.exec_with_args(&anim_code, &args.values) {
        eprintln!("[AnimSetup] texture {id}: {error}");
    }
}
