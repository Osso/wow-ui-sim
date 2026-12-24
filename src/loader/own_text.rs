//! The elements of a frame that draws its own text: `<FontString>` gives the
//! font, justification and color of an EditBox or a message frame, and
//! `<HighlightColor>` the color of an EditBox selection highlight.
//!
//! `<EditBox><FontString inherits="ChatFontNormal" justifyH="LEFT"/></EditBox>`
//! describes the frame's own text, not a child region. Blizzard's input box
//! templates set their text font this way (InputBoxVisualTemplate:
//! `<FontString inherits="ChatFontNormal"/>`), so a SearchBoxTemplate box
//! shows white ChatFontNormal text in the client. UIErrorsFrame and the Wrath
//! chat frames do the same for their messages.

use crate::lua_api::LoaderEnv;

use super::error::LoadError;
use super::helpers::{escape_lua_string, lua_global_ref};
use super::xml_color::lua_channels;

/// Frames whose `<FontString>` element is the font of their own text.
const TEXT_FRAMES: &str =
    r#"kind == "EditBox" or kind == "MessageFrame" or kind == "ScrollingMessageFrame""#;
const EDIT_BOXES: &str = r#"kind == "EditBox""#;

/// The frame's own `<FontString>` element, else the nearest one in its
/// template chain.
fn resolve_font_string(
    frame_xml: &crate::xml::FrameXml,
    inherits: &str,
) -> Option<crate::xml::FontStringXml> {
    if let Some(font_string) = frame_xml.font_string_child() {
        return Some(font_string.clone());
    }
    crate::xml::get_template_chain(inherits)
        .iter()
        .rev()
        .find_map(|entry| entry.frame.font_string_child().cloned())
}

/// The EditBox's own `<HighlightColor>`, else the nearest one in its template
/// chain.
fn resolve_editbox_highlight_color(
    frame_xml: &crate::xml::FrameXml,
    inherits: &str,
) -> Option<crate::xml::ColorXml> {
    if let Some(color) = frame_xml.highlight_color() {
        return Some(color.clone());
    }
    crate::xml::get_template_chain(inherits)
        .iter()
        .rev()
        .find_map(|entry| entry.frame.highlight_color().cloned())
}

/// Lua that runs `body` with `box` as the frame `box_ref`, if its object type
/// `kind` meets the condition `kinds`.
fn typed_block(box_ref: &str, kinds: &str, body: &str) -> String {
    format!(
        "do local box = {box} local kind = box and box.GetObjectType and box:GetObjectType()\n\
         if {kinds} then\n{body}end end\n",
        box = lua_global_ref(box_ref),
    )
}

/// The Lua argument for a justification: the named one, else `kept`.
fn justify_argument(named: Option<&str>, kept: &str) -> String {
    named.map_or_else(
        || kept.to_string(),
        |justify| format!("\"{}\"", escape_lua_string(justify)),
    )
}

/// Lua that applies `font_string` to the frame `box_ref`: the font object it
/// inherits, then the justification and color it names. The font object
/// brings no justification of its own here: a SearchBoxTemplate box, whose
/// element names only ChatFontNormal, stays "LEFT" in the client.
fn generate_font_code(box_ref: &str, font_string: &crate::xml::FontStringXml) -> String {
    let mut body = String::from("local h, v = box:GetJustifyH(), box:GetJustifyV()\n");
    if let Some(inherits) = font_string.inherits.as_deref() {
        for name in inherits
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            body.push_str(&format!(
                "local fo = _G[\"{}\"] if fo then box:SetFontObject(fo) end\n",
                escape_lua_string(name)
            ));
        }
    }
    let justify_h = justify_argument(font_string.justify_h.as_deref(), "h");
    let justify_v = justify_argument(font_string.justify_v.as_deref(), "v");
    body.push_str(&format!(
        "box:SetJustifyH({justify_h})\nbox:SetJustifyV({justify_v})\n"
    ));
    if let Some(color) = font_string.color.as_ref() {
        let channels = lua_channels(color, 1.0).join(", ");
        body.push_str(&format!("box:SetTextColor({channels})\n"));
    }
    typed_block(box_ref, TEXT_FRAMES, &body)
}

/// Apply the `<FontString>` and `<HighlightColor>` elements of `frame_xml`
/// (or of its template chain `inherits`) to the frame `box_ref_name`.
pub fn apply_own_text_with_ref(
    env: &LoaderEnv<'_>,
    frame_xml: &crate::xml::FrameXml,
    box_name: &str,
    box_ref_name: &str,
    inherits: &str,
) -> Result<(), LoadError> {
    let mut code = resolve_font_string(frame_xml, inherits)
        .map(|font_string| generate_font_code(box_ref_name, &font_string))
        .unwrap_or_default();
    if let Some(color) = resolve_editbox_highlight_color(frame_xml, inherits) {
        let channels = lua_channels(&color, 1.0).join(", ");
        let body = format!("box:SetHighlightColor({channels})\n");
        code.push_str(&typed_block(box_ref_name, EDIT_BOXES, &body));
    }
    if code.is_empty() {
        return Ok(());
    }
    env.exec(&code).map_err(|e| {
        LoadError::Lua(format!(
            "Failed to apply the text elements of {box_name}: {e}"
        ))
    })
}
