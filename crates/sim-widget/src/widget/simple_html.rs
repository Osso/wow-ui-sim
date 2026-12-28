//! SimpleHTML frame state data structures.

use super::FontProperties;
use super::frame_types::{Color, FontFlags, TextJustify};
use std::collections::HashMap;

/// The text types of a SimpleHTML frame. Each has a style of its own.
pub const TEXT_TYPES: [&str; 4] = ["p", "h1", "h2", "h3"];

/// The text type that `name` names; the case of ASCII letters does not count.
pub fn text_type(name: &str) -> Option<&'static str> {
    TEXT_TYPES
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(name))
}

/// The style of one text type.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    /// Without a font, the text is drawn in the style of "p".
    pub font: Option<String>,
    pub font_size: f32,
    pub font_flags: FontFlags,
    pub text_color: Color,
    pub shadow_color: Color,
    pub shadow_offset: (f32, f32),
    pub spacing: f32,
    /// Alignment of text without a block tag.
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub indented_word_wrap: bool,
    /// The groups that a direct call or the XML has set: the linked Font object
    /// no longer supplies them.
    pub explicit: FontProperties,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: None,
            font_size: 14.0,
            font_flags: FontFlags::default(),
            text_color: Color::new(1.0, 1.0, 1.0, 1.0),
            shadow_color: Color::new(0.0, 0.0, 0.0, 0.0),
            shadow_offset: (0.0, 0.0),
            spacing: 0.0,
            justify_h: TextJustify::Center,
            justify_v: TextJustify::Center,
            indented_word_wrap: false,
            explicit: FontProperties::default(),
        }
    }
}

/// State for a SimpleHTML frame.
#[derive(Debug)]
pub struct SimpleHtmlData {
    pub hyperlink_format: String,
    pub resize_to_fit_contents: bool,
    /// The styles that a caller or the XML has set, by [`TEXT_TYPES`].
    pub text_styles: HashMap<&'static str, TextStyle>,
    /// FontString of each text block that a hyperlink script has named, by
    /// block index.
    pub block_regions: HashMap<usize, u64>,
}

impl SimpleHtmlData {
    /// The style that draws a text type: its own when it has a font, or the
    /// whole style of "p". Single fields are not inherited.
    pub fn drawn_style(&self, text_type: &str) -> TextStyle {
        self.text_styles
            .get(text_type)
            .filter(|style| style.font.is_some())
            .or_else(|| self.text_styles.get("p"))
            .cloned()
            .unwrap_or_default()
    }
}

impl Default for SimpleHtmlData {
    fn default() -> Self {
        Self {
            hyperlink_format: "|H%s|h%s|h".to_string(),
            resize_to_fit_contents: false,
            text_styles: HashMap::new(),
            block_regions: HashMap::new(),
        }
    }
}
