//! MessageFrame text rendering.

use iced::{Point, Rectangle};

use super::hyperlink_input::TextLayouts;
use super::quad_builders::color_with_alpha;
use crate::render::QuadBatch;
use crate::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, SpanRect, StyledTextRequest,
    TextLayoutCacheRequest, TextStyle, emit_inline_markup_quads, emit_styled_text_quads,
    inline_markup_height, inline_text_span_rects, measure_text_height, styled_text_span_rects,
};
use crate::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::lua_api::message_frame::MessageFrameData;
use wow_ui_sim::lua_api::simple_html::document::{Hyperlink, character_spans, hyperlinks};
use wow_ui_sim::render::font::{LineRule, WowFontSystem, line_height, message_slot_pitch};
use wow_ui_sim::render::indented_wrap::indent_in_units;
use wow_ui_sim::render::inline_markup::has_inline_icons;
use wow_ui_sim::render::{choose_plural_words, strip_wow_markup};
use wow_ui_sim::widget::{Frame, TextJustify};

/// Render stored messages for a MessageFrame, word-wrapped to the frame width.
///
/// The newest message that is not scrolled away is at the edge its insert mode
/// names. Older messages follow until the available vertical space is exhausted.
pub fn emit_message_frame_text(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    bounds: Rectangle,
    data: &MessageFrameData,
    (alpha, elapsed_secs): (f32, f64),
    is_drawn: impl Fn(usize) -> bool,
) {
    if data.messages.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    let shown = visible_messages(&mut render.layouts(), f, data, bounds);
    for (msg_idx, y, height) in shown {
        let msg = &data.messages[msg_idx];
        let msg_alpha = message_fade_alpha(data, msg, elapsed_secs);
        if msg_alpha <= 0.0 || !is_drawn(msg_idx) {
            continue;
        }
        let shown_text = choose_plural_words(&msg.text);
        let line = MessageLine {
            bounds,
            msg,
            text: &shown_text,
            y,
            height,
            alpha: alpha * msg_alpha,
        };
        render_message(render, f, line);
    }
}

/// The ID of message `index` if its FontString is in another draw layer. Of equal IDs, the FontString
/// belongs to the last message.
pub fn moved_line(
    data: &MessageFrameData,
    index: usize,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<i64> {
    let id = data.messages[index].message_id?;
    let line = registry.get(*data.message_font_strings.get(&id)?)?;
    registry.moved_message_line(line)?;
    let last = data.messages.iter().rposition(|m| m.message_id == Some(id));
    (last == Some(index)).then_some(id)
}

/// The float error allowed where a slot ends exactly at the frame's edge.
const SLOT_TOLERANCE: f32 = 0.001;

/// The slot grid of a native MessageFrame (answer 213): a message takes whole
/// slots, of a pitch that is not the drawn line pitch.
struct SlotGrid {
    /// The height of one line of the frame's font, without spacing.
    line: f32,
    pitch: f32,
    count: usize,
}

impl SlotGrid {
    /// None for a ScrollingMessageFrame, which is not a native widget.
    fn of(atlas: &GlyphAtlas, f: &Frame, box_height: f32) -> Option<Self> {
        if f.object_type_name.as_deref() == Some("ScrollingMessageFrame") {
            return None;
        }
        let ppu = atlas.line_px_per_unit();
        let (font_size, spacing) = scaled_text(f);
        let line = line_height(font_size, f.drawn_line_rule(ppu))?;
        let pitch = message_slot_pitch(font_size, spacing, ppu);
        let count = ((box_height + SLOT_TOLERANCE) / pitch).floor() as usize;
        Some(Self { line, pitch, count })
    }

    /// The height messages may take: the slots, or all of a frame without them.
    fn limit(grid: Option<&Self>, box_height: f32) -> f32 {
        grid.map_or(box_height, |grid| {
            grid.count as f32 * grid.pitch + SLOT_TOLERANCE
        })
    }

    /// The height of the slots a message of `height` takes.
    fn advance(&self, height: f32) -> f32 {
        (height / self.line + 0.5).floor() * self.pitch
    }
}

/// A message that fits, with its text height and the height it takes.
struct Measured {
    index: usize,
    height: f32,
    advance: f32,
}

/// `(message, top, height)` of the messages that fit, newest first. `insert_message` puts a new
/// message at the start of the list in mode TOP, else at the end.
fn visible_messages(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    data: &MessageFrameData,
    bounds: Rectangle,
) -> Vec<(usize, f32, f32)> {
    let total = data.messages.len();
    let scroll = data.scroll_offset.max(0) as usize;
    if data.insert_mode == "TOP" {
        let measured = measure_visible_messages(text, f, &data.messages, scroll..total, bounds);
        place_messages(&measured, bounds, true)
    } else {
        let newest_first = (0..total.saturating_sub(scroll)).rev();
        let measured = measure_visible_messages(text, f, &data.messages, newest_first, bounds);
        place_messages(&measured, bounds, false)
    }
}

/// Mode TOP starts at the top edge and goes down, mode BOTTOM starts at the bottom edge and goes
/// up. VERIFIED for `ScrollingMessageFrame.lua:592-601`; INFERRED for native message frames.
fn place_messages(
    measured: &[Measured],
    bounds: Rectangle,
    top_down: bool,
) -> Vec<(usize, f32, f32)> {
    let mut used = 0.0;
    let place = |message: &Measured| {
        let y = if top_down {
            bounds.y + used
        } else {
            bounds.y + bounds.height - used - message.height
        };
        used += message.advance;
        (message.index, y, message.height)
    };
    measured.iter().map(place).collect()
}

pub struct MessageFrameTextRenderer<'a> {
    pub batch: &'a mut QuadBatch,
    pub font_sys: &'a mut WowFontSystem,
    pub glyph_atlas: &'a mut GlyphAtlas,
}

impl MessageFrameTextRenderer<'_> {
    fn layouts(&mut self) -> TextLayouts<'_> {
        TextLayouts {
            fonts: self.font_sys,
            atlas: self.glyph_atlas,
        }
    }
}

/// Compute fade alpha for a single message.
///
/// WoW MessageFrame fading: after `time_visible` seconds the message starts
/// fading out over `fade_duration` seconds, with optional `fade_power` curve.
/// Returns 1.0 (fully visible) → 0.0 (fully faded).
fn message_fade_alpha(
    data: &MessageFrameData,
    msg: &wow_ui_sim::lua_api::message_frame::Message,
    now: f64,
) -> f32 {
    if !data.fading {
        return 1.0;
    }
    if let Some(timers) = &msg.wrath_timers {
        if timers.time_left > 0.0 {
            return 1.0;
        }
        return if data.fade_duration > 0.0 {
            (timers.fade_left / data.fade_duration).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
    }
    let fade_timestamp = msg.timestamp.max(data.override_fade_timestamp);
    let age = now - fade_timestamp;
    if age <= data.time_visible {
        return 1.0;
    }
    let fade_elapsed = age - data.time_visible;
    if data.fade_duration <= 0.0 || fade_elapsed >= data.fade_duration {
        return 0.0;
    }
    let t = 1.0 - (fade_elapsed / data.fade_duration);
    t.powf(data.fade_power) as f32
}

/// Measure the messages of `newest_first`, in that order, until the frame or
/// its slots are filled.
fn measure_visible_messages(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    messages: &[wow_ui_sim::lua_api::message_frame::Message],
    newest_first: impl Iterator<Item = usize>,
    bounds: Rectangle,
) -> Vec<Measured> {
    let grid = SlotGrid::of(text.atlas, f, bounds.height);
    let limit = SlotGrid::limit(grid.as_ref(), bounds.height);
    let mut result = Vec::new();
    let mut used = 0.0;

    for index in newest_first {
        let height = message_height(text, f, &messages[index], bounds.width);
        if height <= 0.0 {
            continue;
        }
        let advance = grid.as_ref().map_or(height, |grid| grid.advance(height));
        if used + advance > limit {
            break;
        }
        used += advance;
        result.push(Measured {
            index,
            height,
            advance,
        });
    }
    result
}

/// Height of one wrapped message. A message with inline icons is measured by
/// the layout that draws it.
fn message_height(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    msg: &wow_ui_sim::lua_api::message_frame::Message,
    width: f32,
) -> f32 {
    let shown = choose_plural_words(&msg.text);
    if !has_inline_icons(&shown) {
        let bounds = Rectangle {
            x: 0.0,
            y: 0.0,
            width,
            height: 0.0,
        };
        let layout = message_layout(text.atlas, f);
        let shape = message_shape(f, &shown, bounds, layout);
        let look = (f.font_outline, f.shadow_offset);
        return measure_text_height(text.fonts, text.atlas, (shape, look));
    }
    icon_message_height(text, f, (msg, &shown), width)
}

fn icon_message_height(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    (msg, shown): (&wow_ui_sim::lua_api::message_frame::Message, &str),
    width: f32,
) -> f32 {
    let line = MessageLine {
        bounds: Rectangle {
            x: 0.0,
            y: 0.0,
            width,
            height: 0.0,
        },
        msg,
        text: shown,
        y: 0.0,
        height: 0.0,
        alpha: 1.0,
    };
    let runs = [message_run(f, &line)];
    let request = message_inline_request(f, &line, &runs, text.atlas);
    inline_markup_height(text.fonts, text.atlas, &request)
}

/// Render a single message at the given y position with word wrapping. Inline
/// icons are drawn by the function FontStrings use, and fade with the line.
fn render_message(render: &mut MessageFrameTextRenderer<'_>, f: &Frame, line: MessageLine<'_>) {
    if has_inline_icons(line.text) {
        let runs = [message_run(f, &line)];
        let request = message_inline_request(f, &line, &runs, render.glyph_atlas);
        emit_inline_markup_quads(
            render.batch,
            render.font_sys,
            render.glyph_atlas,
            &request,
            true,
        );
    } else {
        render_plain_message(render, f, &line);
    }
}

fn render_plain_message(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    line: &MessageLine<'_>,
) {
    let layout = message_layout(render.glyph_atlas, f);
    let request = plain_message_request(f, line, layout);
    emit_styled_text_quads(render.batch, render.font_sys, render.glyph_atlas, request);
}

/// A message without icons as drawing and hit tests lay it out.
fn plain_message_request<'a>(
    f: &'a Frame,
    line: &MessageLine<'a>,
    layout: (f32, LineRule),
) -> StyledTextRequest<'a> {
    StyledTextRequest {
        shape: message_shape(f, line.text, line.text_bounds(), layout),
        style: render_message_style(f, line),
        pre_stripped: None,
    }
}

/// The layout of one message, to measure and to draw it.
fn message_shape<'a>(
    f: &'a Frame,
    text: &'a str,
    bounds: Rectangle,
    (indent, rule): (f32, LineRule),
) -> TextLayoutCacheRequest<'a> {
    let (font_size, spacing) = scaled_text(f);
    TextLayoutCacheRequest {
        text,
        bounds,
        font_path: f.font.as_deref(),
        font_size,
        word_wrap: true,
        max_lines: 0,
        spacing,
        rule,
        indent,
    }
}

/// The frame's indented-wrap offset, in the screen units its text is laid out
/// in, and the line rule of its messages.
fn message_layout(atlas: &GlyphAtlas, f: &Frame) -> (f32, LineRule) {
    let indent = indent_in_units(f.indented_word_wrap, atlas.raster_scale());
    (indent, f.drawn_line_rule(atlas.line_px_per_unit()))
}

fn message_run<'a>(f: &Frame, line: &MessageLine<'a>) -> InlineTextRun<'a> {
    InlineTextRun {
        text: line.text,
        color: render_message_style(f, line).color,
    }
}

fn message_inline_request<'a>(
    f: &'a Frame,
    line: &MessageLine<'_>,
    runs: &'a [InlineTextRun<'a>],
    atlas: &GlyphAtlas,
) -> InlineTextRequest<'a> {
    let (indent, rule) = message_layout(atlas, f);
    let style = render_message_style(f, line);
    let (font_size, spacing) = scaled_text(f);
    InlineTextRequest {
        runs,
        bounds: line.text_bounds(),
        font_path: f.font.as_deref(),
        font_size,
        icon_scale: f.effective_scale,
        window: atlas.window_shape(),
        justify_h: style.justify_h,
        justify_v: style.justify_v,
        word_wrap: true,
        max_lines: 0,
        spacing,
        rule,
        glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
        shadow_color: style.shadow,
        shadow_offset: style.shadow_offset,
        outline: style.outline,
        alpha: style.color[3],
        indent,
    }
}

/// Font size and line spacing in screen pixels, scaled as FontString text is.
fn scaled_text(f: &Frame) -> (f32, f32) {
    (
        f.font_size * f.effective_scale,
        f.text_line_spacing * f.effective_scale,
    )
}

/// The line takes its color from the message and its shadow from the frame.
fn render_message_style(f: &Frame, line: &MessageLine<'_>) -> TextStyle {
    TextStyle {
        color: [line.msg.r, line.msg.g, line.msg.b, line.msg.a * line.alpha],
        shadow: (f.shadow_color.a > 0.0).then(|| color_with_alpha(&f.shadow_color, line.alpha)),
        shadow_offset: f.shadow_offset,
        outline: f.font_outline,
        justify_h: f.justify_h,
        justify_v: TextJustify::Left,
        alpha_gradient: None,
    }
}

struct MessageLine<'a> {
    bounds: Rectangle,
    msg: &'a wow_ui_sim::lua_api::message_frame::Message,
    /// The text of `msg` as its FontString holds it (`docs/specs/plural-words.md`).
    text: &'a str,
    y: f32,
    height: f32,
    alpha: f32,
}

impl MessageLine<'_> {
    fn text_bounds(&self) -> Rectangle {
        Rectangle {
            x: self.bounds.x,
            y: self.y,
            width: self.bounds.width,
            height: self.height,
        }
    }
}

/// A shown line of a MessageFrame that holds hyperlinks.
pub(super) struct LinkLine {
    /// Place among the shown lines, from the newest.
    pub(super) slot: usize,
    /// Where the line is drawn.
    pub(super) bounds: Rectangle,
    pub(super) links: Vec<Hyperlink>,
    /// The hit rectangles of `links`; `span` is the index in `links`.
    pub(super) rects: Vec<SpanRect>,
}

/// The line with hyperlinks of MessageFrame `f` that is drawn at `pos`. A faded
/// line stays a target (INFERRED, clean-room answer 199c).
pub(super) fn link_line_at(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    data: &MessageFrameData,
    bounds: Rectangle,
    pos: Point,
) -> Option<LinkLine> {
    if !bounds.contains(pos) || !data.messages.iter().any(|msg| msg.text.contains("|H")) {
        return None;
    }
    let shown = visible_messages(text, f, data, bounds).into_iter();
    let (slot, (msg_idx, y, height)) = shown
        .enumerate()
        .find(|&(_, (_, y, height))| pos.y >= y && pos.y < y + height)?;
    let msg = &data.messages[msg_idx];
    let shown_text = choose_plural_words(&msg.text);
    let line = MessageLine {
        bounds,
        msg,
        text: &shown_text,
        y,
        height,
        alpha: 1.0,
    };
    let links = hyperlinks(line.text);
    (!links.is_empty()).then(|| LinkLine {
        slot,
        bounds: line.text_bounds(),
        rects: message_span_rects(text, f, &line, &links),
        links,
    })
}

fn message_span_rects(
    text: &mut TextLayouts<'_>,
    f: &Frame,
    line: &MessageLine<'_>,
    links: &[Hyperlink],
) -> Vec<SpanRect> {
    let spans = character_spans(&strip_wow_markup(line.text), links);
    if has_inline_icons(line.text) {
        let runs = [message_run(f, line)];
        let request = message_inline_request(f, line, &runs, text.atlas);
        inline_text_span_rects(text.fonts, text.atlas, &request, true, &spans)
    } else {
        let layout = message_layout(text.atlas, f);
        let request = plain_message_request(f, line, layout);
        styled_text_span_rects(text.fonts, text.atlas, request, &spans)
    }
}

#[cfg(test)]
#[path = "message_frame_render_tests.rs"]
mod tests;
