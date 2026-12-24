//! MessageFrame text rendering.

use iced::Rectangle;

use super::quad_builders::{color_with_alpha, screen_shadow_offset};
use wow_ui_sim::lua_api::message_frame::MessageFrameData;
use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::render::font::WowFontSystem;
use wow_ui_sim::render::glyph::{
    GlyphAtlas, InlineTextRequest, InlineTextRun, StyledTextRequest, TextLayoutCacheRequest,
    TextStyle, emit_inline_markup_quads, emit_styled_text_quads, inline_markup_height,
    measure_text_height,
};
use wow_ui_sim::render::indented_wrap::indent_in_units;
use wow_ui_sim::render::inline_markup::has_inline_icons;
use wow_ui_sim::render::shader::GLYPH_ATLAS_TEX_INDEX;
use wow_ui_sim::widget::{Frame, TextJustify};

/// Render stored messages for a MessageFrame, word-wrapped to the frame width.
///
/// The newest message that is not scrolled away is at the edge its insert mode
/// names. Older messages follow until the available vertical space is exhausted.
pub fn emit_message_frame_text(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    id: u64,
    bounds: Rectangle,
    mf_map: &std::collections::HashMap<u64, MessageFrameData>,
    alpha: f32,
    elapsed_secs: f64,
) {
    let Some(data) = mf_map.get(&id) else { return };
    if data.messages.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }

    for (msg_idx, y, height) in visible_messages(render, f, data, bounds) {
        let msg = &data.messages[msg_idx];
        let msg_alpha = message_fade_alpha(data, msg, elapsed_secs);
        if msg_alpha <= 0.0 {
            continue;
        }
        let line = MessageLine {
            bounds,
            msg,
            y,
            height,
            alpha: alpha * msg_alpha,
        };
        render_message(render, f, line);
    }
}

/// `(message, top, height)` of the messages that fit, newest first. `insert_message` puts a new
/// message at the start of the list in mode TOP, else at the end.
fn visible_messages(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    data: &MessageFrameData,
    bounds: Rectangle,
) -> Vec<(usize, f32, f32)> {
    let total = data.messages.len();
    let scroll = data.scroll_offset.max(0) as usize;
    if data.insert_mode == "TOP" {
        let measured = measure_visible_messages(render, f, &data.messages, scroll..total, bounds);
        place_messages(&measured, bounds, true)
    } else {
        let newest_first = (0..total.saturating_sub(scroll)).rev();
        let measured = measure_visible_messages(render, f, &data.messages, newest_first, bounds);
        place_messages(&measured, bounds, false)
    }
}

/// Mode TOP starts at the top edge and goes down, mode BOTTOM starts at the bottom edge and goes
/// up. VERIFIED for `ScrollingMessageFrame.lua:592-601`; INFERRED for native message frames.
fn place_messages(
    measured: &[(usize, f32)],
    bounds: Rectangle,
    top_down: bool,
) -> Vec<(usize, f32, f32)> {
    let mut used = 0.0;
    let place = |&(msg_idx, height): &(usize, f32)| {
        let y = if top_down {
            bounds.y + used
        } else {
            bounds.y + bounds.height - used - height
        };
        used += height;
        (msg_idx, y, height)
    };
    measured.iter().map(place).collect()
}

pub struct MessageFrameTextRenderer<'a> {
    pub batch: &'a mut QuadBatch,
    pub font_sys: &'a mut WowFontSystem,
    pub glyph_atlas: &'a mut GlyphAtlas,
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

/// Measure the messages of `newest_first`, returning (index, height) pairs in
/// that order, until available height is filled.
fn measure_visible_messages(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    messages: &[wow_ui_sim::lua_api::message_frame::Message],
    newest_first: impl Iterator<Item = usize>,
    bounds: Rectangle,
) -> Vec<(usize, f32)> {
    let mut result = Vec::new();
    let mut used_height = 0.0;

    for i in newest_first {
        let h = message_height(render, f, &messages[i], bounds.width);
        if h <= 0.0 {
            continue;
        }
        if used_height + h > bounds.height {
            break;
        }
        used_height += h;
        result.push((i, h));
    }
    result
}

/// Height of one wrapped message. A message with inline icons is measured by
/// the layout that draws it.
fn message_height(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    msg: &wow_ui_sim::lua_api::message_frame::Message,
    width: f32,
) -> f32 {
    if !has_inline_icons(&msg.text) {
        let bounds = Rectangle {
            x: 0.0,
            y: 0.0,
            width,
            height: 0.0,
        };
        let indent = message_indent(render, f);
        let shape = message_shape(f, &msg.text, bounds, indent);
        return measure_text_height(render.font_sys, render.glyph_atlas, shape);
    }
    icon_message_height(render, f, msg, width)
}

fn icon_message_height(
    render: &mut MessageFrameTextRenderer<'_>,
    f: &Frame,
    msg: &wow_ui_sim::lua_api::message_frame::Message,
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
        y: 0.0,
        height: 0.0,
        alpha: 1.0,
    };
    let runs = [message_run(f, &line)];
    let indent = message_indent(render, f);
    let request = message_inline_request(f, &line, &runs, indent);
    inline_markup_height(render.font_sys, render.glyph_atlas, &request)
}

/// Render a single message at the given y position with word wrapping. Inline
/// icons are drawn by the function FontStrings use, and fade with the line.
fn render_message(render: &mut MessageFrameTextRenderer<'_>, f: &Frame, line: MessageLine<'_>) {
    if has_inline_icons(&line.msg.text) {
        let runs = [message_run(f, &line)];
        let indent = message_indent(render, f);
        let request = message_inline_request(f, &line, &runs, indent);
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
    let indent = message_indent(render, f);
    let shape = message_shape(f, &line.msg.text, line.text_bounds(), indent);
    let style = render_message_style(f, line);
    let request = StyledTextRequest {
        shape,
        style,
        pre_stripped: None,
    };
    emit_styled_text_quads(render.batch, render.font_sys, render.glyph_atlas, request);
}

/// The layout of one message, to measure and to draw it.
fn message_shape<'a>(
    f: &'a Frame,
    text: &'a str,
    bounds: Rectangle,
    indent: f32,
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
        smooth_scaling: false,
        indent,
    }
}

/// The frame's indented-wrap offset, in the screen units its text is laid out in.
fn message_indent(render: &MessageFrameTextRenderer<'_>, f: &Frame) -> f32 {
    indent_in_units(f.indented_word_wrap, render.glyph_atlas.raster_scale())
}

fn message_run<'a>(f: &Frame, line: &MessageLine<'a>) -> InlineTextRun<'a> {
    InlineTextRun {
        text: &line.msg.text,
        color: render_message_style(f, line).color,
    }
}

fn message_inline_request<'a>(
    f: &'a Frame,
    line: &MessageLine<'_>,
    runs: &'a [InlineTextRun<'a>],
    indent: f32,
) -> InlineTextRequest<'a> {
    let style = render_message_style(f, line);
    let (font_size, spacing) = scaled_text(f);
    InlineTextRequest {
        runs,
        bounds: line.text_bounds(),
        font_path: f.font.as_deref(),
        font_size,
        icon_scale: f.effective_scale,
        justify_h: style.justify_h,
        justify_v: style.justify_v,
        word_wrap: true,
        max_lines: 0,
        spacing,
        smooth_scaling: false,
        glyph_tex_index: GLYPH_ATLAS_TEX_INDEX,
        shadow_color: style.shadow,
        shadow_offset: style.shadow_offset,
        outline: style.outline,
        alpha: line.alpha,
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
        shadow_offset: screen_shadow_offset(f),
        outline: f.font_outline,
        justify_h: f.justify_h,
        justify_v: TextJustify::Left,
        alpha_gradient: None,
    }
}

struct MessageLine<'a> {
    bounds: Rectangle,
    msg: &'a wow_ui_sim::lua_api::message_frame::Message,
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

#[cfg(test)]
#[path = "message_frame_render_tests.rs"]
mod tests;
