use super::helpers::escape_lua_string;

pub fn generate_texture_tex_coords_snippet(texture: &crate::xml::TextureXml) -> String {
    let Some(tex_coords) = &texture.tex_coords else {
        return String::new();
    };

    let left = tex_coords.left.unwrap_or(0.0);
    let right = tex_coords.right.unwrap_or(1.0);
    let top = tex_coords.top.unwrap_or(0.0);
    let bottom = tex_coords.bottom.unwrap_or(1.0);
    format!("        tex:SetTexCoord({left}, {right}, {top}, {bottom})\n")
}

pub type SlotAccessor = fn(&crate::xml::FrameXml) -> Option<&crate::xml::TextureXml>;

pub const BUTTON_TEXTURE_SLOT_DEFS: [(&str, &str, SlotAccessor); 6] = [
    (
        "SetNormalTexture",
        "NormalTexture",
        crate::xml::FrameXml::normal_texture,
    ),
    (
        "SetPushedTexture",
        "PushedTexture",
        crate::xml::FrameXml::pushed_texture,
    ),
    (
        "SetHighlightTexture",
        "HighlightTexture",
        crate::xml::FrameXml::highlight_texture,
    ),
    (
        "SetDisabledTexture",
        "DisabledTexture",
        crate::xml::FrameXml::disabled_texture,
    ),
    (
        "SetCheckedTexture",
        "CheckedTexture",
        crate::xml::FrameXml::checked_texture,
    ),
    (
        "SetDisabledCheckedTexture",
        "DisabledCheckedTexture",
        crate::xml::FrameXml::disabled_checked_texture,
    ),
];

/// Resolve the text key for a button: frame attribute takes priority, then inherited templates.
pub fn resolve_button_text_key(frame_xml: &crate::xml::FrameXml, inherits: &str) -> Option<String> {
    if let Some(t) = &frame_xml.text {
        return Some(t.clone());
    }
    if !inherits.is_empty() {
        let template_chain = crate::xml::get_template_chain(inherits);
        return template_chain
            .iter()
            .find_map(|entry| entry.frame.text.clone());
    }
    None
}

pub fn resolve_button_text_child<'a>(
    frame_xml: &'a crate::xml::FrameXml,
    inherits: &str,
) -> Option<crate::xml::FontStringXml> {
    if let Some(button_text) = frame_xml.button_text() {
        return Some(button_text.clone());
    }

    crate::xml::get_template_chain(inherits)
        .iter()
        .rev()
        .find_map(|entry| entry.frame.button_text().cloned())
}

/// Generate Lua code to set text on a button and its Text fontstring child.
pub fn generate_set_text_code(button: &str, text_key: &str) -> String {
    format!(
        "local frame = {button}\nif frame then\n\
         local text = _G[\"{key}\"] or \"{key}\"\n\
         if frame.SetText then frame:SetText(text) end\n\
         if frame.Text and frame.Text.SetText then frame.Text:SetText(text) end\n\
         end\n",
        key = escape_lua_string(text_key),
    )
}

/// Resolve a button font ref slot (NormalFont/HighlightFont/DisabledFont) from a frame
/// or its inherited template chain.
pub fn resolve_button_font_slot(
    frame_xml: &crate::xml::FrameXml,
    inherits: &str,
    accessor: fn(&crate::xml::FrameXml) -> Option<&crate::xml::FontRefXml>,
) -> Option<crate::xml::FontRefXml> {
    if let Some(font_ref) = accessor(frame_xml) {
        return Some(font_ref.clone());
    }
    crate::xml::get_template_chain(inherits)
        .iter()
        .rev()
        .find_map(|entry| accessor(&entry.frame).cloned())
}

pub fn frame_normal_font(frame_xml: &crate::xml::FrameXml) -> Option<&crate::xml::FontRefXml> {
    frame_xml.children.iter().find_map(|c| match c {
        crate::xml::FrameChildElement::NormalFont(f) => Some(f),
        _ => None,
    })
}

pub fn frame_highlight_font(frame_xml: &crate::xml::FrameXml) -> Option<&crate::xml::FontRefXml> {
    frame_xml.children.iter().find_map(|c| match c {
        crate::xml::FrameChildElement::HighlightFont(f) => Some(f),
        _ => None,
    })
}

pub fn frame_disabled_font(frame_xml: &crate::xml::FrameXml) -> Option<&crate::xml::FontRefXml> {
    frame_xml.children.iter().find_map(|c| match c {
        crate::xml::FrameChildElement::DisabledFont(f) => Some(f),
        _ => None,
    })
}

pub fn font_ref_style(font_ref: &crate::xml::FontRefXml) -> Option<&str> {
    font_ref
        .style
        .as_deref()
        .or(font_ref.inherits.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// `button` is a Lua expression, evaluated again at each use.
pub fn generate_button_font_setter(button: &str, method: &str, style: &str) -> String {
    format!(
        "do local fo = _G[\"{style}\"] if fo and {button} and {button}.{method} then {button}:{method}(fo) end end\n",
        style = escape_lua_string(style),
    )
}
