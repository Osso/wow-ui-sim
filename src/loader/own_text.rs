//! The elements of a frame that draws its own text: `<FontString>` gives the
//! font and text style of an EditBox or of the lines of a message frame, and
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
use super::helpers::escape_lua_string;
use super::xml_color::lua_channels;
use super::xml_file::shadow_override_lines;
use super::xml_fontstring::font_override_code;
use super::xml_lua_args::XmlLuaArgs;

const EDIT_BOXES: &str = r#"kind == "EditBox""#;
const MESSAGE_FRAMES: &str = r#"kind == "MessageFrame" or kind == "ScrollingMessageFrame""#;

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

/// Lua that runs `body` with `box` as the frame of the expression `box_ref`, if its object type
/// `kind` meets the condition `kinds`.
fn typed_block(box_ref: &str, kinds: &str, body: &str) -> String {
    format!(
        "do local box = {box_ref} local kind = box and box.GetObjectType and box:GetObjectType()\n\
         if {kinds} then\n{body}end end\n"
    )
}

/// The Lua argument for a justification: the named one, else `kept`.
fn justify_argument(named: Option<&str>, kept: &str) -> String {
    named.map_or_else(
        || kept.to_string(),
        |justify| format!("\"{}\"", escape_lua_string(justify)),
    )
}

/// Lua that links `box` to the Font objects `font_string` inherits.
fn inherits_lines(font_string: &crate::xml::FontStringXml) -> String {
    font_string
        .inherits
        .iter()
        .flat_map(|inherits| inherits.split(','))
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| {
            format!(
                "local fo = _G[\"{}\"] if fo then box:SetFontObject(fo) end\n",
                escape_lua_string(name)
            )
        })
        .collect()
}

fn text_color_line(font_string: &crate::xml::FontStringXml) -> String {
    font_string
        .color
        .as_ref()
        .map_or_else(String::new, |color| {
            let channels = lua_channels(color, 1.0).join(", ");
            format!("box:SetTextColor({channels})\n")
        })
}

/// Lua that applies `font_string` to an EditBox: the font object it inherits,
/// then the justification and color it names. The font object brings no
/// justification of its own here: a SearchBoxTemplate box, whose element names
/// only ChatFontNormal, stays "LEFT" in the client.
fn edit_box_font_code(box_ref: &str, font_string: &crate::xml::FontStringXml) -> String {
    let mut body = String::from("local h, v = box:GetJustifyH(), box:GetJustifyV()\n");
    body.push_str(&inherits_lines(font_string));
    let justify_h = justify_argument(font_string.justify_h.as_deref(), "h");
    let justify_v = justify_argument(font_string.justify_v.as_deref(), "v");
    body.push_str(&format!(
        "box:SetJustifyH({justify_h})\nbox:SetJustifyV({justify_v})\n"
    ));
    body.push_str(&text_color_line(font_string));
    typed_block(box_ref, EDIT_BOXES, &body)
}

/// Lua for the `font` attribute, `<FontHeight>`, `outline` and `monochrome`.
/// `font` names a Font object or a font file; a file applies only with a height.
fn font_file_lines(font_string: &crate::xml::FontStringXml) -> String {
    let height = font_string.font_height.as_ref().and_then(|h| h.value());
    let mut body = String::new();
    if let Some(font) = font_string.font.as_deref().map(escape_lua_string) {
        let set_file = height.map_or_else(String::new, |height| {
            format!(" else box:SetFont(\"{font}\", {height}, \"\")")
        });
        body.push_str(&format!(
            "do local fo = _G[\"{font}\"] if fo then box:SetFontObject(fo){set_file} end end\n"
        ));
    }
    if let Some(line) = font_override_code("box", font_string) {
        body.push_str(&format!("{line}\n"));
    }
    body
}

/// Lua for the style the element gives the message lines over its font.
fn line_style_lines(font_string: &crate::xml::FontStringXml) -> String {
    let mut body = String::new();
    // INFERRED: a named justification ends inheritance, as SetJustifyH does.
    for (method, justify) in [
        ("SetJustifyH", &font_string.justify_h),
        ("SetJustifyV", &font_string.justify_v),
    ] {
        if let Some(justify) = justify {
            let justify = escape_lua_string(justify);
            body.push_str(&format!("box:{method}(\"{justify}\")\n"));
        }
    }
    if let Some(spacing) = font_string.spacing {
        body.push_str(&format!("box:SetSpacing({spacing})\n"));
    }
    if let Some(shadow) = &font_string.shadow {
        body.push_str(&shadow_override_lines("box", shadow));
    }
    if let Some(indented) = font_string.indented {
        body.push_str(&format!("box:SetIndentedWordWrap({indented})\n"));
    }
    body
}

/// Lua that applies `font_string` to a message frame: it configures the font
/// of the message lines. Its color is the frame's text color only; `AddMessage`
/// without a color stays white.
fn message_frame_font_code(box_ref: &str, font_string: &crate::xml::FontStringXml) -> String {
    let body = [
        inherits_lines(font_string),
        font_file_lines(font_string),
        line_style_lines(font_string),
        text_color_line(font_string),
    ]
    .concat();
    typed_block(box_ref, MESSAGE_FRAMES, &body)
}

fn font_string_code(box_ref: &str, font_string: &crate::xml::FontStringXml) -> String {
    edit_box_font_code(box_ref, font_string) + &message_frame_font_code(box_ref, font_string)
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
    let font_string = resolve_font_string(frame_xml, inherits);
    let highlight = resolve_editbox_highlight_color(frame_xml, inherits);
    if font_string.is_none() && highlight.is_none() {
        return Ok(());
    }
    let mut args = XmlLuaArgs::default();
    let box_ref = args.bind_frame_ref(box_ref_name);
    let mut code = font_string
        .map(|font_string| font_string_code(&box_ref, &font_string))
        .unwrap_or_default();
    if let Some(color) = highlight {
        let channels = lua_channels(&color, 1.0).join(", ");
        let body = format!("box:SetHighlightColor({channels})\n");
        code.push_str(&typed_block(&box_ref, EDIT_BOXES, &body));
    }
    env.exec_with_args(&code, &args.values).map_err(|e| {
        LoadError::Lua(format!(
            "Failed to apply the text elements of {box_name}: {e}"
        ))
    })
}
