pub mod metrics;
pub mod simple_html;
pub mod style;
mod truncation;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::render::font::{LineRule, TextFace, WowFontSystem, line_height, shadow_room};
use crate::render::indented_wrap::{Wrap, drawn_line_count, indent_in_units, line_room};
use crate::render::inline_markup::WindowShape;
use crate::render::single_line::Line;
use crate::render::single_line::drawn_line;
use crate::render::single_line::non_space_wraps;
use crate::widget::editbox::content_width;
use crate::widget::{TextOutline, TextScreen, WidgetType};
use metrics::approximate_text_height;
use metrics::approximate_text_width;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::cell::RefCell;
use std::rc::Rc;
pub(super) use style::get_max_lines;
pub(super) use style::set_max_lines;

struct AutoTextHeightState {
    fits_html: bool,
    is_fontstring: bool,
    multiline_editbox: bool,
    has_text: bool,
    blank_fontstring: bool,
    height_is_text_auto: bool,
    height: f32,
}

pub fn resolved_frame_width(state: &LuaState, id: u64) -> f32 {
    let Ok(sim) = borrow_state(state) else {
        return 0.0;
    };
    let mut cache = crate::layout::LayoutCache::default();
    crate::layout::compute_frame_rect_cached(
        &sim.widgets,
        id,
        sim.screen_width,
        sim.screen_height,
        &mut cache,
    )
    .rect
    .width
    .max(0.0)
}

fn update_auto_text_height(
    state: &mut LuaState,
    id: u64,
    mark_rect_dirty: bool,
    string_height: fn(&LuaState, u64, Option<f32>) -> f64,
) {
    let Some(current) = read_auto_text_height_state(state, id) else {
        return;
    };
    if current.fits_html {
        let height = simple_html::measure_document_height(state, id);
        apply_auto_text_height(state, id, height, mark_rect_dirty);
        return;
    }
    if current.blank_fontstring && current.height_is_text_auto {
        // No text leaves no text height; `minimum_extent` gives the region's.
        apply_auto_text_height(state, id, 0.0, mark_rect_dirty);
        return;
    }
    if !should_update_auto_text_height(&current) {
        return;
    }
    let Ok(wrap_width) = text_measurement_wrap_width(state, id) else {
        return;
    };
    let height = if current.multiline_editbox {
        editbox_auto_height(state, id, wrap_width)
    } else {
        string_height(state, id, wrap_width) as f32
    };
    apply_auto_text_height(state, id, height, mark_rect_dirty);
}

/// The height a multiline EditBox takes from its text (answer 213): the string
/// height and the vertical insets. A newline at the end adds one line without
/// spacing, and an empty string takes one line. The text wraps at the width in
/// which it is drawn.
fn editbox_auto_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f32 {
    let mut measured = MeasuredText::of(state, id);
    let ends_with_newline = measured.drop_trailing_newline();
    let text_scale = frame_text_scale_value(state, id) as f32;
    let (size, rule) = (measured.source.font_size, measured.source.rule);
    let line = line_height(size, rule).unwrap_or(0.0) * text_scale;
    let (insets, scale) = borrow_state(state)
        .ok()
        .and_then(|sim| {
            let frame = sim.widgets.get(id)?;
            Some((frame.editbox_text_insets, frame.effective_scale.max(1e-6)))
        })
        .unwrap_or_default();
    let drawn_width = wrap_width
        .map(|width| content_width(width, insets, scale))
        .filter(|&width| width > 0.0);
    let wrap = wrap_before_text_scale(state, id, drawn_width);
    let string = measured.height(state, wrap) as f32;
    let body = if string > 0.0 { string } else { line };
    let trailing = if ends_with_newline { line } else { 0.0 };
    let (_, _, top, bottom) = insets;
    body + trailing + top + bottom
}

fn apply_auto_text_height(state: &mut LuaState, id: u64, height: f32, mark_rect_dirty: bool) {
    let Ok(mut sim) = borrow_state_mut(state) else {
        return;
    };
    let Some(frame) = sim.widgets.get(id) else {
        return;
    };
    let tolerance = if frame.uses_item45_fontstring_measurement() {
        0.0
    } else {
        f32::EPSILON
    };
    if (frame.height - height).abs() <= tolerance && frame.height_is_text_auto {
        return;
    }
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return;
    };
    frame.height = height;
    frame.height_is_text_auto = true;
    if mark_rect_dirty {
        sim.widgets.mark_rect_dirty(id);
    }
}

fn read_auto_text_height_state(state: &LuaState, id: u64) -> Option<AutoTextHeightState> {
    let sim = borrow_state(state).ok()?;
    sim.widgets.get(id).map(|frame| AutoTextHeightState {
        fits_html: frame.fits_simple_html_contents(),
        is_fontstring: frame.widget_type == WidgetType::FontString,
        multiline_editbox: frame.widget_type == WidgetType::EditBox && frame.editbox_multi_line,
        has_text: frame.text.as_ref().is_some_and(|text| !text.is_empty()),
        blank_fontstring: frame.widget_type == WidgetType::FontString && frame.has_no_text(),
        height_is_text_auto: frame.height_is_text_auto,
        height: frame.height,
    })
}

fn should_update_auto_text_height(current: &AutoTextHeightState) -> bool {
    (current.multiline_editbox || (current.is_fontstring && current.has_text))
        && (current.height.abs() <= f32::EPSILON || current.height_is_text_auto)
}

/// Whether `change` in a frame around `frame` can change its measured text.
#[inline]
pub fn text_follows(frame: &crate::widget::Frame, change: MeasurementInputChange) -> bool {
    let scale = matches!(change, MeasurementInputChange::Scale);
    auto_height_follows_layout(frame) || scale && auto_size_follows_pixels(frame)
}

/// Whether the text of `frame` sets its width or its height. Letters and lines
/// take whole screen pixels, so the lines in a fixed width can change too.
#[inline]
fn auto_size_follows_pixels(frame: &crate::widget::Frame) -> bool {
    frame.widget_type == WidgetType::FontString
        && (frame.width_is_text_auto || frame.height_is_text_auto)
        && !frame.has_no_text()
}

/// Whether an auto text height can change without a change of the frame's own
/// text or size: an anchored span sets the wrap width, an indent in screen
/// pixels changes with the scale at any width, and so do the line height and
/// the padding of an EditBox.
#[inline]
fn auto_height_follows_layout(frame: &crate::widget::Frame) -> bool {
    let auto_height = frame.height_is_text_auto || frame.fits_simple_html_contents();
    auto_height
        && (frame.has_pinned_horizontal_span()
            || frame.indented_word_wrap
            || frame.widget_type == WidgetType::EditBox)
}

pub fn update_auto_text_width(state: &mut LuaState, id: u64) {
    let should_update = {
        let Ok(sim) = borrow_state(state) else {
            return;
        };
        sim.widgets.get(id).is_some_and(|frame| {
            frame.widget_type == WidgetType::FontString
                && (frame.width == 0.0 || frame.width_is_text_auto)
        })
    };
    if !should_update {
        return;
    }

    let width = measure_text_width(state, id) as f32;
    if store_auto_text_width(state, id, width) {
        crate::lua_api::frame::methods::core_state::size::mark_nearest_layout_parent_dirty(
            state, id,
        );
    }
}

fn store_auto_text_width(state: &LuaState, id: u64, width: f32) -> bool {
    let Ok(mut sim) = borrow_state_mut(state) else {
        return false;
    };
    let Some(frame) = sim.widgets.get_mut(id) else {
        return false;
    };
    let tolerance = if frame.uses_item45_fontstring_measurement() {
        0.0
    } else {
        0.5
    };
    let width_changed = (frame.width - width).abs() > tolerance;
    if frame.width_is_text_auto && !width_changed {
        return false;
    }
    frame.width = width;
    frame.width_is_text_auto = true;
    sim.widgets.mark_rect_dirty(id);
    true
}

#[derive(Clone, Copy)]
pub enum MeasurementInputChange {
    IntrinsicExtent,
    WrapWidth,
    HeightPreservingRect,
    FontResource,
    /// `SetTextScale`: a string height measured at the same face size stays.
    TextScale,
    /// The effective scale or the screen: a string height measured at the same
    /// face size and window stays (answer 288).
    Scale,
}

impl MeasurementInputChange {
    fn is_font_extent(&self) -> bool {
        matches!(self, Self::FontResource | Self::TextScale)
    }

    fn clears_string_height(&self) -> bool {
        matches!(
            self,
            Self::IntrinsicExtent | Self::FontResource | Self::HeightPreservingRect
        )
    }

    fn changes_width(&self) -> bool {
        !matches!(self, Self::WrapWidth | Self::HeightPreservingRect)
    }
}

#[inline]
pub fn refresh_after_measurement_input_change(
    state: &mut LuaState,
    id: u64,
    change: MeasurementInputChange,
) {
    if change.clears_string_height() {
        clear_string_size(state, id);
    }
    if change.is_font_extent() && !invalidate_font_extent(state, id) {
        return;
    }
    if change.changes_width() {
        update_auto_text_width(state, id);
    }
    let mark_rect_dirty = !matches!(change, MeasurementInputChange::HeightPreservingRect);
    let string_height = match change {
        MeasurementInputChange::TextScale => stored_or_measured_height,
        _ => measure_text_height,
    };
    update_auto_text_height(state, id, mark_rect_dirty, string_height);
}

fn clear_string_size(state: &LuaState, id: u64) {
    if let Ok(mut sim) = borrow_state_mut(state)
        && let Some(frame) = sim.widgets.get_mut(id)
    {
        frame.clear_string_size();
    }
}

fn invalidate_font_extent(state: &LuaState, id: u64) -> bool {
    let Ok(mut sim) = borrow_state_mut(state) else {
        return false;
    };
    sim.widgets.mark_visual_dirty(id);
    let Some(frame) = sim.widgets.get(id) else {
        return false;
    };
    if frame.widget_type != WidgetType::FontString {
        // A multiline EditBox takes its height from its text and font.
        return frame.widget_type == WidgetType::EditBox && frame.editbox_multi_line;
    }
    let has_text = frame.text.as_deref().is_some_and(|text| !text.is_empty());
    sim.widgets.queue_geometry_change(id);
    has_text
}

pub fn refresh_text_measurements(state: &mut LuaState, id: u64) {
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::IntrinsicExtent);
}

pub fn frame_text_value(
    sim: &SimState,
    frame: &crate::widget::Frame,
    stripped: bool,
) -> Option<String> {
    let own_text = || {
        if stripped {
            frame.text_stripped.clone().or_else(|| frame.text.clone())
        } else {
            frame.text.clone()
        }
    };

    if !matches!(
        frame.widget_type,
        WidgetType::Button | WidgetType::CheckButton
    ) {
        return own_text();
    }

    frame
        .children_keys
        .get("Text")
        .and_then(|&cid| sim.widgets.get(cid))
        .and_then(|child| {
            if stripped {
                child.text_stripped.clone().or_else(|| child.text.clone())
            } else {
                child.text.clone()
            }
        })
        .or_else(own_text)
}

/// The text of a frame and the font it is measured in. The size is in frame
/// units before the text scale.
pub struct FrameText {
    pub text: String,
    font: Option<String>,
    pub font_size: f32,
    outline: TextOutline,
    shadow_room: u32,
    pub rule: LineRule,
    window: WindowShape,
}

impl FrameText {
    pub fn face(&self) -> TextFace<'_> {
        TextFace {
            path: self.font.as_deref(),
            size: self.font_size,
            outline: self.outline,
            shadow_room: self.shadow_room,
            rule: self.rule,
            window: self.window,
        }
    }
}

pub fn frame_text_measurement(state: &LuaState, id: u64) -> FrameText {
    let sim = borrow_state(state).expect("sim state should exist");
    let Some(frame) = sim.widgets.get(id) else {
        return FrameText {
            text: String::new(),
            font: None,
            font_size: 12.0,
            outline: TextOutline::None,
            shadow_room: 0,
            rule: LineRule::Pixel { px_per_unit: 1.0 },
            window: WindowShape::STANDARD,
        };
    };
    let measurement_frame = text_measurement_frame(&sim, frame);
    FrameText {
        text: frame_text_value(&sim, measurement_frame, true).unwrap_or_default(),
        font: measurement_frame.font.clone(),
        font_size: measurement_frame.font_size,
        outline: measurement_frame.font_outline,
        shadow_room: shadow_room(measurement_frame.shadow_offset),
        rule: measurement_frame.measured_line_rule(sim.px_per_unit()),
        window: sim.window_shape(),
    }
}

pub fn text_measurement_frame<'a>(
    sim: &'a SimState,
    frame: &'a crate::widget::Frame,
) -> &'a crate::widget::Frame {
    if frame.widget_type == WidgetType::EditBox {
        return frame;
    }
    frame
        .children_keys
        .get("Text")
        .and_then(|&id| sim.widgets.get(id))
        .unwrap_or(frame)
}

pub fn frame_text_scale_value(state: &LuaState, id: u64) -> f64 {
    borrow_state(state)
        .expect("sim state should exist")
        .widgets
        .get(id)
        .map(|frame| frame.text_scale.max(0.0))
        .unwrap_or(1.0)
}

pub fn measure_text_width(state: &LuaState, id: u64) -> f64 {
    let source = frame_text_measurement(state, id);
    let markup = frame_inline_icon_markup(state, id);
    let width = match (state_fonts(state), markup) {
        (Some(fonts), Some(markup)) => fonts
            .borrow_mut()
            .measure_markup_width(&markup, &source.face()),
        (Some(fonts), None) => fonts
            .borrow_mut()
            .measure_text_width(&source.text, &source.face()),
        (None, markup) => approximate_widest_line_width(&source, markup.as_deref()),
    };
    f64::from(width) * frame_text_scale_value(state, id)
}

/// The width without a font system. Inline |T/|A icons take their width.
pub fn approximate_widest_line_width(source: &FrameText, markup: Option<&str>) -> f32 {
    let size = source.font_size;
    let Some(markup) = markup else {
        return approximate_text_width(&source.text, size);
    };
    let metrics = source.face().icon_metrics();
    crate::render::inline_markup::widest_line_width(markup, (metrics, 0.0), |_, piece| {
        approximate_text_width(piece, size)
    })
}

pub fn state_fonts(state: &LuaState) -> Option<Rc<RefCell<WowFontSystem>>> {
    let app = state.app_data::<crate::lua_api::env::WowLuaAppData>()?;
    app.font_system.clone()
}

/// The measured text with its escapes, when it holds an inline icon.
pub fn frame_inline_icon_markup(state: &LuaState, id: u64) -> Option<String> {
    let sim = borrow_state(state).expect("sim state should exist");
    let frame = sim.widgets.get(id)?;
    let measurement_frame = text_measurement_frame(&sim, frame);
    frame_text_value(&sim, measurement_frame, false)
        .filter(|text| crate::render::inline_markup::has_inline_icons(text))
}

pub fn text_screen(sim: &SimState) -> TextScreen {
    TextScreen {
        px_per_unit: sim.px_per_unit(),
        window: (sim.physical_screen_width, sim.physical_screen_height),
    }
}

pub fn stored_string_height(state: &LuaState, id: u64) -> Option<f64> {
    let sim = borrow_state(state).expect("sim state should exist");
    sim.widgets.get(id)?.stored_string_height(text_screen(&sim))
}

fn stored_or_measured_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f64 {
    stored_string_height(state, id).unwrap_or_else(|| measure_text_height(state, id, wrap_width))
}

/// A new line limit changes no stored height and no resolved rectangle. The next
/// resolve uses the stored height, or measures with the new limit (answer 286 a).
fn follow_line_limit(state: &mut LuaState, id: u64) {
    if stored_string_height(state, id).is_none() {
        let resolved = has_resolved_rect(state, id);
        update_auto_text_height(state, id, !resolved, measure_text_height);
    }
}

fn has_resolved_rect(state: &LuaState, id: u64) -> bool {
    borrow_state(state).is_ok_and(|sim| sim.widgets.get(id).is_some_and(|frame| frame.rect_valid))
}

/// A resolve clears the string height. Then the client draws the text again, and to
/// place inline textures it measures and stores the height, except with the vertical
/// justification TOP (answer 286 a). A setter that clears nothing calls this before it writes.
pub fn keep_drawn_string_height(state: &LuaState, id: u64) -> LuaResult<()> {
    let places_icons = borrow_state(state)?.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == WidgetType::FontString
            && frame.rect_valid
            && frame.justify_v != crate::widget::TextJustify::Left
    });
    if places_icons && frame_inline_icon_markup(state, id).is_some() {
        read_string_height(state, id)?;
    }
    Ok(())
}

/// The string height of `id`. A FontString keeps it until its next clear
/// (answer 286 a); reading it resolves no rectangle.
pub fn read_string_height(state: &LuaState, id: u64) -> LuaResult<f64> {
    if let Some(height) = stored_string_height(state, id) {
        return Ok(height);
    }
    let wrap_width = text_measurement_wrap_width(state, id)?;
    let height = measure_text_height(state, id, wrap_width);
    let mut sim = borrow_state_mut(state)?;
    let screen = text_screen(&sim);
    if let Some(frame) = sim.widgets.get_mut(id)
        && frame.widget_type == WidgetType::FontString
    {
        frame.store_string_height(screen, height);
    }
    Ok(height)
}

pub fn measure_text_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f64 {
    let wrap = wrap_before_text_scale(state, id, wrap_width);
    MeasuredText::of(state, id).height(state, wrap)
}

/// The spacing that the height of the text of `frame` is measured with, and the
/// factor of the result. A pixel line holds the text scale; an exact string
/// height has none (answer 216 d).
pub fn string_height_terms(frame: &crate::widget::Frame) -> (f32, f64) {
    if frame.font_string_exact_line_height {
        (frame.text_line_spacing, 1.0)
    } else {
        let spacing = frame.spacing_before_text_scale();
        (spacing, frame.text_scale.max(0.0))
    }
}

/// Whether `frame` holds text for the client's line count, string height and
/// `IsTruncated()`: the written text counts, so escapes alone are text
/// (answer 419).
pub fn has_written_text(sim: &SimState, frame: &crate::widget::Frame) -> bool {
    frame_text_value(sim, frame, false).is_some_and(|text| !text.is_empty())
}

/// The explicit width, before the text scale, that cuts the one line of a
/// FontString with word wrap off; never a width from anchors.
fn cutting_width(frame: &crate::widget::Frame) -> Option<f32> {
    let cuts = frame.widget_type == WidgetType::FontString
        && !frame.word_wrap
        && !frame.width_is_text_auto
        && !non_space_wraps(frame)
        && frame.width > 0.0;
    let text_scale = (frame.text_scale as f32).max(f32::MIN_POSITIVE);
    cuts.then(|| frame.width / text_scale)
}

/// What the height of the text of a frame is measured from.
struct MeasuredText {
    source: FrameText,
    has_text: bool,
    cutting_width: Option<f32>,
    /// The text with its escapes, when it holds an inline icon.
    markup: Option<String>,
    spacing: f32,
    /// What the measured height is multiplied by.
    scale: f64,
}

impl MeasuredText {
    fn of(state: &LuaState, id: u64) -> Self {
        let sim = borrow_state(state).expect("sim state should exist");
        let frame = sim.widgets.get(id);
        let (spacing, scale) = frame.map_or((0.0, 1.0), string_height_terms);
        let has_text =
            frame.is_some_and(|frame| has_written_text(&sim, text_measurement_frame(&sim, frame)));
        let cutting_width = frame.and_then(cutting_width);
        drop(sim);
        Self {
            source: frame_text_measurement(state, id),
            has_text,
            cutting_width,
            markup: frame_inline_icon_markup(state, id),
            spacing,
            scale,
        }
    }

    /// Remove one newline at the end of the text. True when there was one.
    fn drop_trailing_newline(&mut self) -> bool {
        let ends_with_newline = self.source.text.ends_with('\n');
        if ends_with_newline {
            self.source.text.pop();
            let markup = self.markup.as_mut();
            if let Some(markup) = markup.filter(|markup| markup.ends_with('\n')) {
                markup.pop();
            }
        }
        ends_with_newline
    }

    /// The height of the text as `wrap` lays it out, at its text scale.
    fn height(&self, state: &LuaState, wrap: Wrap) -> f64 {
        if !self.has_text {
            return 0.0;
        }
        let height = match state_fonts(state) {
            Some(fonts) => self.shaped_height(&mut fonts.borrow_mut(), wrap),
            None => self.approximate_height(wrap),
        };
        // A line counts before its content is read (answer 419).
        height.max(self.line_height()) as f64 * self.scale
    }

    fn line_height(&self) -> f32 {
        line_height(self.source.font_size, self.source.rule).unwrap_or(0.0)
    }

    fn shaped_height(&self, fonts: &mut crate::render::font::WowFontSystem, wrap: Wrap) -> f32 {
        let face = self.source.face();
        // Inline |T/|A icons: one line at least, lines raised to tall icons.
        match self.markup.as_deref() {
            Some(markup) => {
                let kept = self.kept_markup(fonts, markup);
                fonts.measure_markup_height(&kept, &face, wrap, self.spacing)
            }
            None => fonts.measure_text_height(&self.source.text, &face, wrap, self.spacing),
        }
    }

    /// What the cut leaves of `markup`: a lost icon does not raise its line
    /// (answer 419, point 2).
    fn kept_markup(&self, fonts: &mut WowFontSystem, markup: &str) -> String {
        if self.cutting_width.is_none() {
            return markup.to_string();
        }
        let line = Line {
            text: markup,
            face: self.source.face(),
            width: self.cutting_width,
            lines: 1,
            word_wrap: false,
            non_space_wrap: false,
            indent: 0.0,
        };
        drawn_line(fonts, &line).text
    }

    /// Whether the text is icons alone that leave the cutting width. Without a
    /// font system nothing is cut, so only this case loses its icons.
    fn loses_its_icons(&self) -> bool {
        self.source.text.is_empty()
            && self.cutting_width.is_some_and(|width| {
                let widest = approximate_widest_line_width(&self.source, self.markup.as_deref());
                widest > line_room(width, &self.source.face())
            })
    }

    /// The height without a font system.
    fn approximate_height(&self, wrap: Wrap) -> f32 {
        let (size, rule) = (self.source.font_size, self.source.rule);
        let height = approximate_text_height(&self.source.text, size, wrap, self.spacing, rule);
        let Some(markup) = &self.markup else {
            return height;
        };
        if self.loses_its_icons() {
            return height;
        }
        let Some(line_height) = line_height(size, rule) else {
            return height;
        };
        let metrics = self.source.face().icon_metrics();
        let heights = crate::render::inline_markup::line_heights(markup, metrics);
        let raised: f32 = heights
            .iter()
            .take(drawn_line_count(heights.len(), wrap.max_lines))
            .map(|line| line - line_height)
            .sum();
        height.max(line_height) + raised
    }
}

/// The wrap of the text of `id` as laid out at its font size. Drawing lays out
/// the glyphs at the text scale in the unscaled width; measurement lays them out
/// unscaled and scales the result, so it divides the width and the indent.
pub fn wrap_before_text_scale(state: &LuaState, id: u64, width: Option<f32>) -> Wrap {
    let text_scale = (frame_text_scale_value(state, id) as f32).max(f32::MIN_POSITIVE);
    Wrap {
        width: width.map(|width| width / text_scale),
        indent: local_indent(state, id) / text_scale,
        max_lines: truncation::string_height_lines(state, id),
    }
}

/// The indented-wrap offset of a FontString in its local units.
fn local_indent(state: &LuaState, id: u64) -> f32 {
    let sim = borrow_state(state).expect("sim state should exist");
    let Some(frame) = sim.widgets.get(id) else {
        return 0.0;
    };
    let indented = frame.indented_word_wrap && frame.widget_type == WidgetType::FontString;
    let pixels_per_unit = sim.px_per_unit() * frame.effective_scale;
    indent_in_units(indented, pixels_per_unit)
}

/// Remeasure the text after a change of the UI scale or the screen size. Both
/// change the pixels of a letter, anchored wrap widths and the indent in local
/// units.
pub fn refresh_text_after_display_change(state: &mut LuaState) {
    let change = MeasurementInputChange::Scale;
    for id in display_dependent_text(state, change) {
        refresh_after_measurement_input_change(state, id, change);
    }
}

fn display_dependent_text(state: &LuaState, change: MeasurementInputChange) -> Vec<u64> {
    let sim = borrow_state(state).expect("sim state should exist");
    sim.widgets
        .iter_ids()
        .filter(|&id| {
            sim.widgets
                .get(id)
                .is_some_and(|frame| text_follows(frame, change))
        })
        .collect()
}

pub fn text_measurement_wrap_width(state: &LuaState, id: u64) -> LuaResult<Option<f32>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .and_then(|frame| resolve_text_wrap_width(&sim, frame)))
}

pub fn resolve_text_wrap_width(sim: &SimState, frame: &crate::widget::Frame) -> Option<f32> {
    constrained_text_width(sim, frame).filter(|&width| frame.word_wrap && width > 0.0)
}

/// The width the text of `frame` is laid out in; none when the text sets it.
pub fn constrained_text_width(sim: &SimState, frame: &crate::widget::Frame) -> Option<f32> {
    crate::render::single_line::constrained_width(frame, || {
        let size = (sim.screen_width, sim.screen_height);
        crate::layout::compute_frame_rect(&sim.widgets, frame.id, size.0, size.1).width
    })
}
