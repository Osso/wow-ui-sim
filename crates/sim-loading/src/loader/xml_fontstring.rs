use super::helpers::escape_lua_string;
use super::helpers::get_size_values;
use super::helpers::region_mixin_code;
use super::xml_color::{lua_channels, lua_color_name};
use super::xml_file::shadow_override_lines;
use crate::xml::ResolvedFontString;

pub fn generate_fontstring_justify_color(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(justify_h) = fs.xml_justify_h() {
        code.push_str(&format!(
            "\n        fs:SetJustifyH(\"{}\")\n        ",
            justify_h
        ));
    }
    if let Some(justify_v) = fs.xml_justify_v() {
        code.push_str(&format!(
            "\n        fs:SetJustifyV(\"{}\")\n        ",
            justify_v
        ));
    }
    if let Some(color) = &fs.color {
        if let Some(named) = lua_color_name(color) {
            code.push_str(&format!(
                "\n        do local c = _G[\"{named}\"]; if c and c.GetRGBA then fs:SetTextColor(c:GetRGBA()) end end\n        "
            ));
        } else {
            let channels = lua_channels(color, 1.0).join(", ");
            code.push_str(&format!("\n        fs:SetTextColor({channels})\n        "));
        }
    }
    if let Some(shadow) = &fs.shadow {
        code.push_str(&shadow_override_lines("fs", shadow));
    }
}

pub fn generate_fontstring_size(code: &mut String, fs: &crate::xml::FontStringXml) {
    // One size for each node of the font string, bases first.
    for size in &fs.size {
        let (x, y) = get_size_values(size);
        let x = x.filter(|value| *value > 0.0);
        let y = y.filter(|value| *value > 0.0);
        match (x, y) {
            (Some(x), Some(y)) => {
                code.push_str(&format!("\n        fs:SetSize({}, {})\n        ", x, y))
            }
            (Some(x), None) => code.push_str(&format!("\n        fs:SetWidth({})\n        ", x)),
            (None, Some(y)) => code.push_str(&format!("\n        fs:SetHeight({})\n        ", y)),
            _ => {}
        }
    }
}

/// Lua that replaces the height and the flags of the font of `object` by those
/// that `<FontHeight>`, `outline` and `monochrome` of `fs` name.
pub(super) fn font_override_code(object: &str, fs: &crate::xml::FontStringXml) -> Option<String> {
    let height = fs.font_height.as_ref().and_then(|fh| fh.value());
    let flags = fs.xml_font_flags();
    if height.is_none() && flags.is_none() {
        return None;
    }
    let height = height.map_or_else(|| "h".to_string(), |height| height.to_string());
    let flags = flags.map_or_else(|| "fl".to_string(), |flags| format!("\"{flags}\""));
    Some(format!(
        "do local f,h,fl = {object}:GetFont(); if f then {object}:SetFont(f, {height}, {flags}) end end"
    ))
}

pub fn generate_fontstring_font(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(line) = font_override_code("fs", fs) {
        code.push_str(&format!("\n        {line}\n        "));
    }
}

pub fn generate_fontstring_flags(code: &mut String, fs: &crate::xml::FontStringXml) {
    if crate::client_profile::HAS_FONT_STRING_SCALE_ANIMATION_MODE
        && let Some(mode) = fs.xml_scale_animation_mode()
    {
        code.push_str(&format!(
            "\n        fs:SetScaleAnimationMode({mode})\n        "
        ));
    }
    // Word wrap and lines also override what a virtual template set.
    if let Some(word_wrap) = fs.word_wrap {
        code.push_str(&format!("\n        fs:SetWordWrap({word_wrap})\n        "));
    }
    if let Some(non_space_wrap) = fs.non_space_wrap {
        code.push_str(&format!(
            "\n        fs:SetNonSpaceWrap({non_space_wrap})\n        "
        ));
    }
    if let Some(max_lines) = fs.max_lines {
        code.push_str(&format!("\n        fs:SetMaxLines({max_lines})\n        "));
    }
    code.push_str(&super::xml_texture::region_flags_code(
        "fs",
        fs.ignore_parent_alpha,
        fs.ignore_parent_scale,
        fs.collapses_layout,
        fs.round_layout_to_nearest_pixel,
    ));
}

pub fn generate_fontstring_line_style(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(spacing) = fs.spacing {
        code.push_str(&format!("\n        fs:SetSpacing({spacing})\n        "));
    }
    if let Some(indented) = fs.indented {
        code.push_str(&format!(
            "\n        fs:SetIndentedWordWrap({indented})\n        "
        ));
    }
}

pub fn generate_fontstring_mixin_code(fontstring: &ResolvedFontString) -> String {
    let own = fontstring.element.mixin.as_deref().unwrap_or_default();
    let own = own.split(',').map(str::trim).filter(|name| {
        !name.is_empty() && !fontstring.template_mixins.iter().any(|mixin| mixin == name)
    });
    let mut code = String::new();
    for mixin in &fontstring.template_mixins {
        code.push_str(&region_mixin_code("fs", mixin, true));
    }
    for mixin in own {
        code.push_str(&region_mixin_code("fs", mixin, false));
    }
    code
}

pub fn append_fontstring_font_code(code: &mut String, fontstring: &crate::xml::FontStringXml) {
    if let Some(font) = &fontstring.font {
        code.push_str(&format!(
            "\n        fs:SetFontObject(\"{}\")\n        ",
            escape_lua_string(font)
        ));
    }
}

pub fn append_fontstring_text_code(code: &mut String, resolved_text: &Option<String>) {
    if let Some(text) = resolved_text {
        code.push_str(&format!(
            "\n        fs:SetText(\"{}\")\n        ",
            escape_lua_string(text)
        ));
    }
}

/// The justification can also come from a template or a Font object (clean-room 227 and 229).
pub const DEFAULT_FONTSTRING_POINT_LUA: &str = r#"
        do
            local __side = fs:GetJustifyH()
            if __side ~= "LEFT" and __side ~= "RIGHT" then __side = "CENTER" end
            fs:SetPoint(__side, parent, __side, 0, 0)
        end
        "#;

pub fn append_fontstring_alpha_visibility_code(
    code: &mut String,
    fontstring: &crate::xml::FontStringXml,
) {
    if let Some(a) = fontstring.alpha {
        code.push_str(&format!("\n        fs:SetAlpha({})\n        ", a));
    }
    if fontstring.hidden == Some(true) {
        code.push_str("\n        fs:Hide()\n        ");
    }
}
