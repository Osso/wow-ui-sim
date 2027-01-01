use super::helpers::escape_lua_string;
use super::helpers::rand_id;
use super::xml_color::lua_channels;
use super::xml_texture::{texture_color_method, wrap_mode_suffix};

pub fn set_cooldown_xml_values(
    widget: &mut crate::widget::Frame,
    nearest_first: &[&crate::xml::FrameXml],
) {
    type Flag = fn(&crate::xml::FrameXml) -> Option<bool>;
    // One `DerefMut` chain: the fields are then borrowed one by one.
    let cooldown = &mut ***widget;
    let flags: [(&mut bool, Flag); 5] = [
        (&mut cooldown.cooldown_draw_bling, |f| f.draw_bling),
        (&mut cooldown.cooldown_draw_swipe, |f| f.draw_swipe),
        (&mut cooldown.cooldown_draw_edge, |f| f.draw_edge),
        (&mut cooldown.cooldown_reverse, |f| f.reverse),
        (&mut cooldown.cooldown_hide_countdown, |f| {
            f.hide_countdown_numbers
        }),
    ];
    for (field, read) in flags {
        if let Some(value) = nearest_first.iter().find_map(|source| read(source)) {
            *field = value;
        }
    }
    if let Some(circular) = nearest_first
        .iter()
        .find_map(|source| source.use_circular_edge)
    {
        widget.cooldown_edge_scale = crate::widget::cooldown_state::edge_scale(circular);
    }
    if let Some(degrees) = nearest_first.iter().find_map(|source| source.rotation) {
        widget.rotation = degrees.to_radians();
    }
    let minimum = nearest_first
        .iter()
        .find_map(|source| source.minimum_countdown_duration);
    if let Some(milliseconds) = minimum {
        widget.cooldown_min_countdown_duration_ms = milliseconds;
    }
    set_cooldown_layers(widget, nearest_first);
}

/// The layer elements apply one after the other, templates first.
fn set_cooldown_layers(
    cooldown: &mut crate::widget::CooldownState,
    nearest_first: &[&crate::xml::FrameXml],
) {
    for source in nearest_first.iter().rev() {
        for (layer, element) in [
            (&mut cooldown.cooldown_swipe, source.swipe_texture()),
            (&mut cooldown.cooldown_edge, source.edge_texture()),
            (&mut cooldown.cooldown_bling, source.bling_texture()),
        ] {
            if let Some(element) = element {
                let color = element.color.as_ref();
                let color = color.map(|color| super::xml_color::widget_color(color, 0.0));
                layer.apply_element(element.file.clone(), color);
            }
        }
    }
}

pub type ColorSelectSelector =
    fn(&crate::xml::FrameChildElement) -> Option<&crate::xml::TextureXml>;

// Wheel, Value, Alpha: later relativeKey anchors can reference earlier textures.
pub const COLORSELECT_ROLES: [(&str, ColorSelectSelector); 6] = [
    ("ColorWheelTexture", |child| match child {
        crate::xml::FrameChildElement::ColorWheelTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorWheelThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorWheelThumbTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorValueTexture", |child| match child {
        crate::xml::FrameChildElement::ColorValueTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorValueThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorValueThumbTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorAlphaTexture", |child| match child {
        crate::xml::FrameChildElement::ColorAlphaTexture(t) => Some(t),
        _ => None,
    }),
    ("ColorAlphaThumbTexture", |child| match child {
        crate::xml::FrameChildElement::ColorAlphaThumbTexture(t) => Some(t),
        _ => None,
    }),
];

pub fn resolve_colorselect_texture(
    frame: &crate::xml::FrameXml,
    inherits: &str,
    select: ColorSelectSelector,
) -> Option<crate::xml::TextureXml> {
    frame.children.iter().find_map(select).cloned().or_else(|| {
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.children.iter().find_map(select).cloned())
    })
}

pub fn resolved_texture_name(
    texture: &crate::xml::TextureXml,
    parent_name: &str,
    anonymous_prefix: &str,
) -> String {
    texture
        .name
        .as_ref()
        .map(|name| {
            crate::lua_api::globals::create_frame::replace_parent_prefix(name, parent_name)
                .into_owned()
        })
        .unwrap_or_else(|| format!("{}{}", anonymous_prefix, rand_id()))
}

pub fn append_bar_texture_properties(code: &mut String, bar: &crate::xml::TextureXml) {
    // An unsized BarTexture fills its status bar, not the atlas's intrinsic rect.
    append_texture_source_properties(code, "bar", bar, false);
    append_texture_color_property(code, "bar", bar);
}

pub fn append_texture_source_properties(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
    default_atlas_size: bool,
) {
    if let Some(file) = &texture.file {
        code.push_str(&format!(
            "            {var_name}:SetTexture(\"{}\"{})\n",
            escape_lua_string(file),
            wrap_mode_suffix(texture, "")
        ));
    }
    if let Some(atlas) = &texture.atlas {
        let use_atlas_size = texture.use_atlas_size.unwrap_or(default_atlas_size);
        code.push_str(&format!(
            "            {var_name}:SetAtlas(\"{}\", {use_atlas_size}{})\n",
            escape_lua_string(atlas),
            wrap_mode_suffix(texture, "nil, nil, ")
        ));
    }
    if let Some(scale) = texture.scale {
        code.push_str(&format!("            {var_name}:SetScale({scale})\n"));
    }
    code.push_str(&super::xml_texture::drawing_flags_code(var_name, texture));
}

pub fn append_texture_color_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    if let Some(color) = &texture.color {
        let method = texture_color_method(texture);
        let channels = lua_channels(color, 1.0).join(", ");
        code.push_str(&format!("            {var_name}:{method}({channels})\n"));
    }
}

pub fn append_texture_size_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    let Some(size) = &texture.size else {
        return;
    };
    let width = size
        .x
        .or_else(|| size.abs_dimension.as_ref().and_then(|dim| dim.x));
    let height = size
        .y
        .or_else(|| size.abs_dimension.as_ref().and_then(|dim| dim.y));
    match (width, height) {
        (Some(width), Some(height)) => code.push_str(&format!(
            "            {var_name}:SetSize({width}, {height})\n"
        )),
        (Some(width), None) => {
            code.push_str(&format!("            {var_name}:SetWidth({width})\n"))
        }
        (None, Some(height)) => {
            code.push_str(&format!("            {var_name}:SetHeight({height})\n"))
        }
        (None, None) => {}
    }
}

pub fn append_texture_tex_coords_property(
    code: &mut String,
    var_name: &str,
    texture: &crate::xml::TextureXml,
) {
    let Some(coords) = &texture.tex_coords else {
        return;
    };
    if let (Some(left), Some(right), Some(top), Some(bottom)) =
        (coords.left, coords.right, coords.top, coords.bottom)
    {
        code.push_str(&format!(
            "            {var_name}:SetTexCoord({left}, {right}, {top}, {bottom})\n"
        ));
    }
}
