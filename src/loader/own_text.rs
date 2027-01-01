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
use sim_loading::loader::own_text::EDIT_BOXES;
use sim_loading::loader::own_text::font_string_code;
use sim_loading::loader::own_text::resolve_editbox_highlight_color;
use sim_loading::loader::own_text::resolve_font_string;
use sim_loading::loader::own_text::typed_block;

use super::error::LoadError;
use super::xml_color::lua_channels;
use super::xml_lua_args::XmlLuaArgs;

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
