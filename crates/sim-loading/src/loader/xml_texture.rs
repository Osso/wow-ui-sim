//! Texture creation from XML definitions.

use crate::client_profile::{HAS_ROUND_LAYOUT, XML_HAS_LAYOUT_FLAGS};
use crate::xml::collect_texture_mixins;

use super::helpers::emit_region_parent_refs;
use super::helpers::emit_region_size;
use super::helpers::escape_lua_string;
use super::xml_color::{lua_channels, lua_color_name};
use std::borrow::Cow;

/// The text that follows the source argument of `SetTexture` or `SetAtlas` when
/// the XML states wrap modes. `skipped` holds the arguments before them.
pub fn wrap_mode_suffix(texture: &crate::xml::TextureXml, skipped: &str) -> String {
    wrap_mode_arguments(texture).map_or_else(String::new, |modes| format!(", {skipped}{modes}"))
}

/// The Lua arguments `horizontal, vertical` of the XML wrap modes.
pub fn wrap_mode_arguments(texture: &crate::xml::TextureXml) -> Option<String> {
    let modes = texture.xml_wrap_modes();
    modes.iter().any(Option::is_some).then(|| {
        modes
            .map(|mode| {
                mode.map_or_else(|| "nil".into(), |m| format!("\"{}\"", escape_lua_string(m)))
            })
            .join(", ")
    })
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
    let Some(bar) = bar.filter(|_| cfg!(modern_retail_api)) else {
        return String::new();
    };
    // Each attribute applies alone; the element without one changes nothing.
    let mut code = String::from("\n");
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

/// Lua for the attributes of a texture that set one flag or number of its drawing; nothing
/// without the attributes.
pub fn drawing_flags_code(object: &str, texture: &crate::xml::TextureXml) -> String {
    let mut code = String::new();
    if let Some(snap) = texture.snap_to_pixel_grid {
        code.push_str(&format!("{object}:SetSnapToPixelGrid({snap})\n"));
    }
    if let Some(bias) = texture.texel_snapping_bias {
        code.push_str(&format!("{object}:SetTexelSnappingBias({bias})\n"));
    }
    code.push_str(&region_flags_code(
        object,
        texture.ignore_parent_alpha,
        texture.ignore_parent_scale,
        texture.collapses_layout,
        texture.round_layout_to_nearest_pixel,
    ));
    code
}

/// Lua for the flags of every region type that the schema of the client has.
pub(super) fn region_flags_code(
    object: &str,
    ignore_parent_alpha: Option<bool>,
    ignore_parent_scale: Option<bool>,
    collapses_layout: Option<bool>,
    round_layout: Option<bool>,
) -> String {
    let flags = [
        (
            XML_HAS_LAYOUT_FLAGS,
            "IgnoreParentAlpha",
            ignore_parent_alpha,
        ),
        (
            XML_HAS_LAYOUT_FLAGS,
            "IgnoreParentScale",
            ignore_parent_scale,
        ),
        (XML_HAS_LAYOUT_FLAGS, "CollapsesLayout", collapses_layout),
        (HAS_ROUND_LAYOUT, "RoundLayoutToNearestPixel", round_layout),
    ];
    let mut code = String::new();
    for (in_schema, name, value) in flags {
        if let Some(value) = value.filter(|_| in_schema) {
            code.push_str(&format!("\n{object}:Set{name}({value})\n"));
        }
    }
    code
}

/// Generate Lua code for texture source (file or atlas) and size.
///
/// `is_mask`: MaskTextures default to `useAtlasSize=true` when not explicit,
/// matching WoW behavior where masks auto-size from their atlas.  This matters
/// because the mask frame must be larger than the icon so the icon samples only
/// the opaque center of the mask texture.
pub fn generate_texture_source_code(texture: &crate::xml::TextureXml, is_mask: bool) -> String {
    let mut code = String::new();
    code.push_str(&emit_file_code(texture));
    if let Some(file) = &texture.vector_file {
        code.push_str(&format!("\ntex:SetSVG(\"{}\")\n", escape_lua_string(file)));
    }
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
pub fn generate_texture_visual_code(texture: &crate::xml::TextureXml, is_line: bool) -> String {
    let mut code = String::new();
    code.push_str(&emit_color_code(texture));
    code.push_str(&emit_gradient_code(texture));
    code.push_str(&emit_tiling_flags_code(texture, is_line));
    code.push_str(&emit_region_parent_refs("tex", &texture.parent_links));
    code
}

/// Generate the copies of the texture mixins (from inherits and direct mixin attr).
pub fn generate_mixin_code(texture: &crate::xml::TextureXml) -> String {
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

pub fn emit_line_thickness(texture: &crate::xml::TextureXml, is_line: bool) -> String {
    if is_line {
        if let Some(t) = texture.thickness {
            return format!("\n        tex:SetThickness({})\n        ", t);
        }
    }
    String::new()
}

/// The `desaturated` and `rotation` attributes of the texture in the Lua variable `var`.
pub fn emit_desaturation_and_rotation(var: &str, texture: &crate::xml::TextureXml) -> String {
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

pub fn emit_texture_visibility(texture: &crate::xml::TextureXml) -> String {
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

/// The parentKeys of the region are published immediately before these anchors are emitted.
/// Only such a direct self-key becomes parent-relative; sibling/missing keys stay unchanged.
pub fn normalize_published_texture_self_key<'a>(
    texture: &crate::xml::TextureXml,
    anchors: &'a crate::xml::AnchorsXml,
) -> Cow<'a, crate::xml::AnchorsXml> {
    let is_self_key = |anchor: &crate::xml::AnchorXml| {
        let relative_key = anchor.relative_key.as_deref();
        relative_key
            .and_then(|key| key.strip_prefix("$parent."))
            .is_some_and(|own| {
                let mut links = texture.parent_links.iter();
                !own.contains('.') && links.any(|link| link.key.as_deref() == Some(own))
            })
    };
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
