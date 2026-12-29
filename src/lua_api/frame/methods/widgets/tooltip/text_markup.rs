//! Presentation-only interpretation of copied tooltip color markup. The escapes
//! are read by [`read_color_escape`]; only the color of a name is found here.
use crate::client_profile::ACTIVE;
use crate::lua_api::global_colors::client_color_rgb;
use crate::widget::{Color, TextSegment};
use rilua::vm::state::LuaState;
use sim_render::wow_markup::{ColorToken, NamedColor, read_color_escape, read_named_color};

pub(crate) fn presentation_segments(state: &mut LuaState, text: &str) -> Vec<TextSegment> {
    parse_tooltip_color_segments(state, text)
        .1
        .into_iter()
        .map(|(text, color)| TextSegment {
            text,
            color: color.map(|(r, g, b)| Color::rgb(r as f32, g as f32, b as f32)),
        })
        .collect()
}

pub(crate) struct ParsedTooltipText {
    pub(crate) text: String,
    pub(crate) color: Option<(f64, f64, f64)>,
    pub(crate) segments: Vec<TooltipColorSegment>,
}

pub(crate) struct TooltipColorSegment {
    pub(crate) text: String,
    pub(crate) color: (f64, f64, f64),
}

pub(crate) fn tooltip_line_text_and_color(
    state: &mut LuaState,
    text: &str,
    explicit_color: Option<(f64, f64, f64)>,
) -> ParsedTooltipText {
    let color = explicit_color.or_else(|| full_line_color_markup(state, text));
    let base_color = color
        .or_else(|| client_color_rgb(state, "NORMAL_FONT_COLOR"))
        .unwrap_or((1.0, 0.82, 0.0));
    let (text, segments) = parse_tooltip_color_segments(state, text);
    let segments = segments
        .into_iter()
        .map(|(text, color)| TooltipColorSegment {
            text,
            color: color.unwrap_or(base_color),
        })
        .collect();
    ParsedTooltipText {
        text,
        color,
        segments,
    }
}

fn full_line_color_markup(state: &mut LuaState, text: &str) -> Option<(f64, f64, f64)> {
    let (length, token) = read_color_escape(text)?;
    if !has_closing_color_reset(&text[length..]) {
        return None;
    }
    match token {
        ColorToken::Literal(rgb) => rgb.map(rgb_from_bytes),
        ColorToken::Named(name) => named_color(state, &name),
        ColorToken::Reset => None,
    }
}

fn has_closing_color_reset(text: &str) -> bool {
    text.ends_with("|r") || text.ends_with("|R")
}

/// The color of an escape; `None` is the color of the row.
type EscapeColor = Option<(f64, f64, f64)>;

/// The text without its color escapes, and its pieces when it has an escape.
fn parse_tooltip_color_segments(
    state: &mut LuaState,
    text: &str,
) -> (String, Vec<(String, EscapeColor)>) {
    let mut stripped = String::with_capacity(text.len());
    let mut segments = Vec::new();
    let mut segment_text = String::new();
    let mut current_color = None;
    let mut color_stack = Vec::new();
    let mut saw_markup = false;
    let mut index = 0;

    while index < text.len() {
        let rest = &text[index..];
        if let Some(markup) = parse_color_markup(state, rest) {
            push_color_segment(&mut segments, &mut segment_text, current_color);
            match markup.action {
                ColorMarkupAction::Push(color) => {
                    color_stack.push(current_color);
                    current_color = color;
                }
                ColorMarkupAction::Pop => {
                    current_color = color_stack.pop().flatten();
                }
            }
            saw_markup = true;
            index += markup.len;
            continue;
        }

        let ch = rest.chars().next().expect("index should be in bounds");
        stripped.push(ch);
        segment_text.push(ch);
        index += ch.len_utf8();
    }

    push_color_segment(&mut segments, &mut segment_text, current_color);
    if !saw_markup {
        segments.clear();
    }

    (stripped, segments)
}

struct ParsedColorMarkup {
    len: usize,
    action: ColorMarkupAction,
}

enum ColorMarkupAction {
    Push(EscapeColor),
    Pop,
}

fn parse_color_markup(state: &mut LuaState, text: &str) -> Option<ParsedColorMarkup> {
    let (len, token) = read_color_escape(text)?;
    let action = match token {
        ColorToken::Literal(rgb) => ColorMarkupAction::Push(rgb.map(rgb_from_bytes)),
        ColorToken::Named(name) => ColorMarkupAction::Push(Some(named_color(state, &name)?)),
        ColorToken::Reset => ColorMarkupAction::Pop,
    };
    Some(ParsedColorMarkup { len, action })
}

fn push_color_segment(
    segments: &mut Vec<(String, EscapeColor)>,
    segment_text: &mut String,
    color: EscapeColor,
) {
    if segment_text.is_empty() {
        return;
    }
    segments.push((std::mem::take(segment_text), color));
}

fn rgb_from_bytes([red, green, blue]: [u8; 3]) -> (f64, f64, f64) {
    (
        f64::from(red) / 255.0,
        f64::from(green) / 255.0,
        f64::from(blue) / 255.0,
    )
}

/// Color of a `|cnNAME:` escape; `None` rejects the escape, which then stays as
/// text. The client rows resolve a name, never the Lua global (answer 178).
fn named_color(state: &mut LuaState, name: &str) -> Option<(f64, f64, f64)> {
    // UNKNOWN for Wrath 3.3.5a: no evidence for `|cn`. A tooltip line keeps the
    // constant that `client_color_rgb` reads there.
    if !ACTIVE.publishes_global_color_rows() {
        return client_color_rgb(state, name);
    }
    match read_named_color(name)? {
        NamedColor::Row(row) => client_color_rgb(state, row),
        NamedColor::Quality(quality) => Some(quality_color(state, quality)),
    }
}

/// The color that `GetItemQualityColor` gives.
fn quality_color(state: &mut LuaState, quality: u8) -> (f64, f64, f64) {
    let (word, _) = crate::c_api::item_quality_color::quality_record(state, i32::from(quality));
    let [red, green, blue, _] = crate::c_api::c_ui_color::channels_from_packed_color(word);
    (red, green, blue)
}
