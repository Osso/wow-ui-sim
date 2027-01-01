//! Text-related RustFn methods: SetText, GetText, font, color, justification, wrapping.

mod formatting;
#[cfg(not(feature = "client-wrath"))]
pub(super) mod letters;
mod metrics;
mod raw_size;
mod simple_html;
mod simple_html_style;
mod style;
mod truncation;
mod update;
pub(crate) use raw_size::font_string_raw_size;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) use style::get_smooth_scaling;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(super) use style::set_desaturate_embedded_textures;
pub(crate) use style::set_smooth_scaling;
pub(super) use style::{get_scale_animation_mode, set_scale_animation_mode};
use update::{store_fontstring_text, update_text_frame};

pub(super) use formatting::{
    apply_default_text, get_font, get_font_height, get_font_object, get_unbounded_string_width,
    get_wrapped_width, scale_text_to_fit, set_font, set_font_height, set_font_object,
    set_font_objects_to_try, set_formatted_text, set_text_height, set_text_to_fit,
    try_apply_default_text,
};
use metrics::{approximate_text_height, approximate_text_layout, approximate_text_width};
pub(super) use style::{
    can_non_space_wrap, can_word_wrap, get_hyperlink_format, get_hyperlinks_enabled,
    get_indented_word_wrap, get_justify_h, get_justify_v, get_max_lines, get_shadow_color,
    get_shadow_offset, get_text_color, get_text_scale, get_word_wrap, set_fixed_color,
    set_hyperlink_format, set_hyperlinks_enabled, set_indented_word_wrap, set_justify_h,
    set_justify_v, set_max_lines, set_non_space_wrap, set_shadow_color, set_shadow_offset,
    set_text_color, set_text_scale, set_word_wrap,
};
pub(super) use truncation::is_truncated;

use super::helpers::val_to_f32;
use crate::lua_api::frame::methods::widgets::tooltip::text_markup::presentation_segments;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, frame_id_from_stack, frame_ref,
    get_or_create_frame_fields, table_set,
};
use crate::lua_api::script_helpers::{
    ScriptRun, ScriptSource, for_each_dispatch_script, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::render::font::{LineRule, TextFace, WowFontSystem, line_height, shadow_room};
use crate::render::indented_wrap::{Wrap, drawn_line_count, indent_in_units, line_room};
use crate::render::inline_markup::WindowShape;
use crate::render::single_line::{Line, drawn_line, fitted_extent, non_space_wraps};
use crate::widget::editbox::content_width;
use crate::widget::{TextOutline, TextScreen, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use simple_html::build_simple_html_text_data;
pub(in crate::lua_api::frame::methods) use simple_html::is_simple_html_frame;
pub(in crate::lua_api::frame::methods) use simple_html_style::{
    get_spacing as get_simple_html_spacing, set_spacing as set_simple_html_spacing,
    update_linked_styles,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::lua_api::frame::methods::button_anchor_hierarchy::ensure_button_text_child;

const BUTTON_TEXT_CHILD_KEYS: [&str; 3] = ["Text", "text", "ButtonText"];

#[derive(Copy, Clone)]
struct TooltipLineValues {
    r: Val,
    g: Val,
    b: Val,
    a: Val,
    wrap: Val,
}

struct AutoTextHeightState {
    fits_html: bool,
    is_fontstring: bool,
    multiline_editbox: bool,
    has_text: bool,
    blank_fontstring: bool,
    height_is_text_auto: bool,
    height: f32,
}

struct LineCountProps {
    has_text: bool,
    wrap_width: Option<f32>,
    /// `WordOrGlyph` as drawing wraps, or `Glyph` with word wrap off: then the text
    /// breaks between any two letters (answer 471).
    breaks: cosmic_text::Wrap,
}

pub(super) fn set_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (value, secret) = read_text_input(state, id, stack_val(state, 2))?;
    if cfg!(feature = "client-wowforever") && matches!(value, Val::Userdata(_)) {
        return Err(rilua::runtime_error("expected text, not userdata"));
    }
    let text = read_text_arg(state, value);
    crate::lua_api::frame::methods::widgets::ensure_lua_text_allowed(state, id, "SetText")?;
    // INFERRED: PTR shares Retail's recorded Text-aspect model.
    if secret && crate::lua_api::frame::methods::misc::secret::uses_recorded_secret_state() {
        use crate::lua_api::frame::methods::misc::secret::{
            TEXT_SECRET_ASPECT, mark_secret_aspect,
        };
        mark_secret_aspect(state, id, TEXT_SECRET_ASPECT)?;
    }
    assign_text(state, id, text, secret)
}

/// Only a FontString takes a secret text from an add-on (`SimpleFontStringAPIDocumentation.lua`).
fn read_text_input(state: &mut LuaState, id: u64, value: Val) -> LuaResult<(Val, bool)> {
    use crate::lua_api::frame::methods::secret_origin::{read_display_input, unwrap_input};
    let is_fontstring = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == WidgetType::FontString);
    if is_fontstring {
        return read_display_input(state, value);
    }
    unwrap_input(state, value)
}

/// Store `text` as `SetText` does.
fn assign_text(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    secret: bool,
) -> LuaResult<u32> {
    let text = match (borrow_state(state)?.widgets.get(id), text) {
        (Some(frame), Some(mut text)) => {
            frame.limit_text(&mut text);
            Some(stored_text(frame, text))
        }
        (_, text) => text,
    };
    if borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(crate::widget::Frame::uses_item45_fontstring_measurement)
    {
        if store_fontstring_text(state, id, &text, secret)? {
            refresh_text_measurements(state, id);
        }
        return Ok(0);
    }
    commit_frame_text(state, id, text, secret, ScriptSource::CallerOrStored)
}

/// The text that `frame` keeps of `text`. An EditBox keeps its `|4` codes, and SimpleHTML
/// chooses the words in each block (`docs/specs/plural-words.md`).
fn stored_text(frame: &crate::widget::Frame, text: String) -> String {
    if matches!(
        frame.widget_type,
        WidgetType::EditBox | WidgetType::SimpleHTML
    ) {
        return text;
    }
    let mut text = crate::render::with_plural_words(text);
    frame.limit_text_bytes(&mut text);
    text
}

pub(crate) fn set_frame_text_value(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    secret: bool,
) -> LuaResult<u32> {
    commit_frame_text(state, id, text, secret, ScriptSource::Stored)
}

fn commit_frame_text(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    secret: bool,
    source: ScriptSource,
) -> LuaResult<u32> {
    let text = truncate_editbox_text(state, id, text)?;
    let tooltip = read_tooltip_line_values(state);
    let stripped_text = stripped_text_for_frame(state, id, text.clone())?;
    let (is_tooltip, should_update_button_child, editbox_text_changed) =
        update_text_frame(state, id, &text, &stripped_text)?;
    sync_button_text_child(state, id, &text, &stripped_text, should_update_button_child)?;
    set_text_secret_origin(state, id, secret)?;
    refresh_text_measurements(state, id);
    if is_tooltip {
        sync_tooltip_text(state, id, text, tooltip)?;
        crate::lua_api::frame::methods::widgets::tooltip::set_line_secret_origin(
            state, id, false, 1, secret,
        )?;
    }
    if editbox_text_changed {
        fire_editbox_text_script(state, id, "OnTextSet", &[], source)?;
    }
    Ok(0)
}

fn truncate_editbox_text(
    state: &LuaState,
    id: u64,
    text: Option<String>,
) -> LuaResult<Option<String>> {
    let Some(mut text) = text else {
        return Ok(None);
    };
    if let Some(frame) = borrow_state(state)?.widgets.get(id) {
        frame.limit_editbox_text(&mut text);
    }
    Ok(Some(text))
}

pub(crate) fn fire_editbox_text_script(
    state: &mut LuaState,
    id: u64,
    handler_name: &str,
    args: &[Val],
    source: ScriptSource,
) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let mut call_args = Vec::with_capacity(args.len() + 1);
    call_args.push(frame_ref(state, id)?);
    call_args.extend_from_slice(args);
    for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
        let _ =
            run_script_entry_reporting(state, ScriptRun::from_source(source), handler, &call_args);
        Ok(())
    })
}

fn read_tooltip_line_values(state: &LuaState) -> TooltipLineValues {
    TooltipLineValues {
        r: stack_val(state, 3),
        g: stack_val(state, 4),
        b: stack_val(state, 5),
        a: stack_val(state, 6),
        wrap: stack_val(state, 7),
    }
}

fn resolved_frame_width(state: &LuaState, id: u64) -> f32 {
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

fn strip_html_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn prepare_stripped_text(widget_type: WidgetType, text: Option<String>) -> Option<String> {
    text.map(|value| {
        if widget_type == WidgetType::SimpleHTML {
            let text = strip_html_tags(&value);
            crate::render::strip_wow_markup(&crate::render::choose_plural_words(&text))
        } else {
            crate::render::strip_wow_markup(&value)
        }
    })
}

fn stripped_text_for_frame(
    state: &LuaState,
    id: u64,
    text: Option<String>,
) -> LuaResult<Option<String>> {
    let widget_type = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.widget_type)
        .unwrap_or(WidgetType::FontString);
    Ok(prepare_stripped_text(widget_type, text))
}

fn sync_button_text_child(
    state: &mut LuaState,
    id: u64,
    text: &Option<String>,
    stripped_text: &Option<String>,
    should_update_button_child: bool,
) -> LuaResult<()> {
    if !should_update_button_child {
        return Ok(());
    }
    let Some(text_child_id) = ensure_button_text_child(state, id)? else {
        return Ok(());
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(text_child) = sim.widgets.get_mut_visual(text_child_id) {
            text_child.text = text.clone();
            text_child.text_stripped = stripped_text.clone();
        }
    }
    refresh_text_measurements(state, text_child_id);
    Ok(())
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

pub(crate) fn refresh_auto_text_height_after_width_change(state: &mut LuaState, id: u64) {
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::WrapWidth);
    refresh_dependent_wrap_heights(state, id, WrapDependencies::Anchors);
}

/// Remeasure the text of `id` and below it after a change of the effective
/// scale: letters take whole screen pixels, so widths change too.
pub(crate) fn refresh_text_after_scale_change(state: &mut LuaState, id: u64) {
    refresh_text_and_dependents(state, id, MeasurementInputChange::Scale);
}

/// Remeasure the wrapped text of `id` and below it after a new parent of the
/// same scale.
pub(crate) fn refresh_text_wrap_after_parent_change(state: &mut LuaState, id: u64) {
    refresh_text_and_dependents(state, id, MeasurementInputChange::WrapWidth);
}

fn refresh_text_and_dependents(state: &mut LuaState, id: u64, change: MeasurementInputChange) {
    refresh_after_measurement_input_change(state, id, change);
    let edges = WrapDependencies::AnchorsAndChildren;
    for dependent in constrained_text_dependents(state, id, edges, change) {
        refresh_after_measurement_input_change(state, dependent, change);
    }
}

#[derive(Clone, Copy)]
enum WrapDependencies {
    Anchors,
    AnchorsAndChildren,
}

fn refresh_dependent_wrap_heights(state: &mut LuaState, id: u64, edges: WrapDependencies) {
    let change = MeasurementInputChange::WrapWidth;
    for dependent in constrained_text_dependents(state, id, edges, change) {
        refresh_after_measurement_input_change(state, dependent, change);
    }
}

/// Whether `change` in a frame around `frame` can change its measured text.
fn text_follows(frame: &crate::widget::Frame, change: MeasurementInputChange) -> bool {
    let scale = matches!(change, MeasurementInputChange::Scale);
    auto_height_follows_layout(frame) || scale && auto_size_follows_pixels(frame)
}

/// Whether the text of `frame` sets its width or its height. Letters and lines
/// take whole screen pixels, so the lines in a fixed width can change too.
fn auto_size_follows_pixels(frame: &crate::widget::Frame) -> bool {
    frame.widget_type == WidgetType::FontString
        && (frame.width_is_text_auto || frame.height_is_text_auto)
        && !frame.has_no_text()
}

/// Whether an auto text height can change without a change of the frame's own
/// text or size: an anchored span sets the wrap width, an indent in screen
/// pixels changes with the scale at any width, and so do the line height and
/// the padding of an EditBox.
fn auto_height_follows_layout(frame: &crate::widget::Frame) -> bool {
    let auto_height = frame.height_is_text_auto || frame.fits_simple_html_contents();
    auto_height
        && (frame.has_pinned_horizontal_span()
            || frame.indented_word_wrap
            || frame.widget_type == WidgetType::EditBox)
}

// A label can wrap against an anchor target's width in its own effective scale.
fn constrained_text_dependents(
    state: &LuaState,
    id: u64,
    edges: WrapDependencies,
    change: MeasurementInputChange,
) -> Vec<u64> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    let mut pending = Vec::new();
    append_wrap_dependencies(&sim, id, edges, &mut pending);
    if pending.is_empty() {
        return Vec::new();
    }
    let mut visited = rustc_hash::FxHashSet::from_iter([id]);
    let mut text = Vec::new();
    while let Some(next) = pending.pop() {
        if !visited.insert(next) {
            continue;
        }
        if sim
            .widgets
            .get(next)
            .is_some_and(|frame| text_follows(frame, change))
        {
            text.push(next);
        }
        append_wrap_dependencies(&sim, next, edges, &mut pending);
    }
    text
}

fn append_wrap_dependencies(
    sim: &SimState,
    id: u64,
    edges: WrapDependencies,
    pending: &mut Vec<u64>,
) {
    if let Some(dependents) = sim.widgets.get_anchor_dependents(id) {
        pending.extend(dependents.iter().copied());
    }
    if matches!(edges, WrapDependencies::AnchorsAndChildren)
        && let Some(frame) = sim.widgets.get(id)
    {
        pending.extend(frame.children.iter().copied());
    }
}

pub(crate) fn update_auto_text_width(state: &mut LuaState, id: u64) {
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
pub(crate) enum MeasurementInputChange {
    IntrinsicExtent,
    WrapWidth,
    HeightPreservingRect,
    FontResource,
    /// `SetTextScale`: a string height measured at the same face size stays.
    TextScale,
    /// The effective scale or the screen: a string height measured at the same
    /// face size and window stays (answer 288).
    Scale,
    /// `SetSmoothScaling`: a stored string height stays (answer 288).
    SmoothScaling,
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

pub(crate) fn refresh_after_measurement_input_change(
    state: &mut LuaState,
    id: u64,
    change: MeasurementInputChange,
) {
    if change.clears_string_height() {
        clear_string_height(state, id);
    }
    if change.is_font_extent() && !invalidate_font_extent(state, id) {
        return;
    }
    if change.changes_width() {
        update_auto_text_width(state, id);
    }
    let mark_rect_dirty = !matches!(change, MeasurementInputChange::HeightPreservingRect);
    let string_height = match change {
        MeasurementInputChange::TextScale | MeasurementInputChange::SmoothScaling => {
            stored_or_measured_height
        }
        _ => measure_text_height,
    };
    update_auto_text_height(state, id, mark_rect_dirty, string_height);
}

fn clear_string_height(state: &LuaState, id: u64) {
    if let Ok(mut sim) = borrow_state_mut(state)
        && let Some(frame) = sim.widgets.get_mut(id)
    {
        frame.clear_string_height();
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

pub(crate) fn refresh_text_measurements(state: &mut LuaState, id: u64) {
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::IntrinsicExtent);
}

fn mirror_tooltip_text_fields(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    tooltip: TooltipLineValues,
) {
    let fields = get_or_create_frame_fields(state, id);
    let text_val = text.map_or(Val::Nil, |value| create_string(state, &value));
    table_set(state, fields, "text", text_val);
    table_set(state, fields, "r", tooltip.r);
    table_set(state, fields, "g", tooltip.g);
    table_set(state, fields, "b", tooltip.b);
    table_set(state, fields, "a", tooltip.a);
    table_set(state, fields, "wrap", tooltip.wrap);

    let args = create_table(state);
    if let Val::Table(args_ref) = args {
        if let Some(table) = state.gc.tables.get_mut(args_ref) {
            let _ = table.raw_set(Val::Num(1.0), text_val, &state.gc.string_arena);
            let _ = table.raw_set(Val::Num(2.0), tooltip.r, &state.gc.string_arena);
            let _ = table.raw_set(Val::Num(3.0), tooltip.g, &state.gc.string_arena);
            let _ = table.raw_set(Val::Num(4.0), tooltip.b, &state.gc.string_arena);
            let _ = table.raw_set(Val::Num(5.0), tooltip.a, &state.gc.string_arena);
            let _ = table.raw_set(Val::Num(6.0), tooltip.wrap, &state.gc.string_arena);
        }
        state.gc.barrier_back(args_ref);
    }
    table_set(state, fields, "args", args);
}

fn replace_tooltip_lines(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    tooltip: TooltipLineValues,
) -> LuaResult<bool> {
    let line = text.map(|text| tooltip_text_line(state, text, tooltip));
    crate::lua_api::frame::methods::widgets::hide_health_bar(state, id)?;
    let mut sim = borrow_state_mut(state)?;
    crate::lua_api::frame::methods::widgets::release_tooltip_attachments(&mut sim, id);
    let td = sim.tooltips.entry(id).or_default();
    td.lines.clear();
    td.anchored_left_lines = 0;
    td.spell_id = None;
    td.shown_item = None;
    let Some(mut line) = line else {
        return Ok(false);
    };
    let show = !line.left_text.is_empty() && td.owner_id.is_some();
    // WM84 section 3: SetText passes explicit row inset zero.
    line.inset = td.extra_inset;
    td.lines.push(line);
    Ok(show)
}

fn tooltip_text_line(
    state: &mut LuaState,
    text: String,
    tooltip: TooltipLineValues,
) -> crate::lua_api::tooltip::TooltipLine {
    let color = (
        val_to_f32(tooltip.r, 1.0),
        val_to_f32(tooltip.g, 1.0),
        val_to_f32(tooltip.b, 1.0),
    );
    crate::lua_api::tooltip::TooltipLine {
        left_segments: presentation_segments(state, &text),
        left_text: text,
        left_color: color,
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: matches!(tooltip.wrap, Val::Bool(true)),
        attachments: Vec::new(),
        inset: 0.0,
    }
}

fn sync_tooltip_text(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    tooltip: TooltipLineValues,
) -> LuaResult<()> {
    mirror_tooltip_text_fields(state, id, text.clone(), tooltip);
    let show = replace_tooltip_lines(state, id, text, tooltip)?;
    crate::lua_api::frame::methods::widgets::tooltip::sync_tooltip_title(state, id)?;
    if show {
        show_tooltip_from_set_text(state, id)?;
    }
    Ok(())
}

fn show_tooltip_from_set_text(state: &mut LuaState, id: u64) -> LuaResult<()> {
    // VERIFIED (R88h200, Retail 70688 and Forever 70707): SetText adds the row,
    // then Show synchronously lays out the owned tooltip.
    crate::lua_api::frame::methods::core_state::visibility::show_or_hide(state, id, true)
}

fn set_text_secret_origin(state: &LuaState, id: u64, secret: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let child = sim.widgets.get(id).and_then(button_text_child_id);
    for frame_id in std::iter::once(id).chain(child) {
        if let Some(frame) = sim.widgets.get_mut(frame_id) {
            frame.secret_text = secret;
        }
    }
    Ok(())
}

fn read_text_arg(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Num(n) => Some(n.to_string()),
        value => crate::lua_api::methods::val_to_shown_text(state, value),
    }
}

pub(super) fn get_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_text_readable(state, id)?;
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(id);
    if let Some(child) = frame.and_then(button_text_child_id) {
        crate::lua_api::frame::methods::secret_origin::require_text_readable(state, child)?;
    }
    let use_stripped = frame
        .map(|f| f.widget_type == WidgetType::SimpleHTML)
        .unwrap_or(false);
    let is_editbox = frame
        .map(|f| f.widget_type == WidgetType::EditBox)
        .unwrap_or(false);
    let text = frame.and_then(|f| frame_text_value(&sim, f, use_stripped));
    drop(sim);
    push_text_result(state, text, is_editbox)
}

fn push_text_result(
    state: &mut LuaState,
    text: Option<String>,
    is_editbox: bool,
) -> LuaResult<u32> {
    match text {
        Some(t) => {
            let s = create_string(state, &t);
            state.push(s);
        }
        None if is_editbox => {
            let s = create_string(state, "");
            state.push(s);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// `FontString:ClearText()` is `SetText("")`, so the automatic size follows.
/// `setter(fontString, bytes)` for XML `bytes`.
pub(crate) fn set_text_byte_limit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let limit = match stack_val(state, 2) {
        Val::Num(bytes) => bytes as u32,
        _ => return Err(rilua::runtime_error("the byte limit is not a number")),
    };
    let empties = borrow_state_mut(state)?
        .widgets
        .get_mut(id)
        .is_some_and(|frame| frame.set_text_byte_limit(limit) && frame.text.is_some());
    if empties {
        assign_text(state, id, Some(String::new()), false)?;
    }
    Ok(0)
}

/// `FontString:GetFieldSize()`: a constant of the client. It is not the limit of
/// `SetText` (answer 341).
pub(super) fn get_field_size(state: &mut LuaState) -> LuaResult<u32> {
    const FIELD_SIZE: f64 = 8191.0;
    frame_id_from_stack(state, 1)?;
    state.push(Val::Num(FIELD_SIZE));
    Ok(1)
}

pub(super) fn clear_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    assign_text(state, id, Some(String::new()), false)
}

fn button_text_child_id(frame: &crate::widget::Frame) -> Option<u64> {
    BUTTON_TEXT_CHILD_KEYS
        .iter()
        .find_map(|key| frame.children_keys.get(*key).copied())
}

pub(super) fn frame_text_value(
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
struct FrameText {
    text: String,
    font: Option<String>,
    font_size: f32,
    outline: TextOutline,
    shadow_room: u32,
    rule: LineRule,
    window: WindowShape,
}

impl FrameText {
    fn face(&self) -> TextFace<'_> {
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

fn frame_text_measurement(state: &LuaState, id: u64) -> FrameText {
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

fn text_measurement_frame<'a>(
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

fn frame_text_scale_value(state: &LuaState, id: u64) -> f64 {
    borrow_state(state)
        .expect("sim state should exist")
        .widgets
        .get(id)
        .map(|frame| frame.text_scale.max(0.0))
        .unwrap_or(1.0)
}

pub(super) fn measure_text_width(state: &LuaState, id: u64) -> f64 {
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

/// The widest line of the text wrapped at `width`, each line measured alone with
/// the spaces at its end (answers 444 and 471): it can be wider than `width`. Text
/// on one line has exactly the width of its full text: stock code compares it with
/// `GetStringWidth` to find wrapped text.
fn measure_wrapped_width(state: &LuaState, id: u64, props: &LineCountProps) -> f64 {
    let Some(width) = props.wrap_width.map(f64::from) else {
        return measure_text_width(state, id);
    };
    let Some(fonts) = state_fonts(state) else {
        return measure_text_width(state, id).min(width);
    };
    let text_scale = frame_text_scale_value(state, id).max(f64::from(f32::MIN_POSITIVE));
    let line_width = (width / text_scale) as f32;
    let source = frame_text_measurement(state, id);
    let markup = frame_inline_icon_markup(state, id);
    let pair = (source.text.as_str(), markup.as_deref());
    let (mut fonts, face) = (fonts.borrow_mut(), source.face());
    let (widest, lines) = fitted_extent(&mut fonts, pair, &face, (line_width, props.breaks));
    drop(fonts);
    if lines > 1 {
        f64::from(widest) * text_scale
    } else {
        measure_text_width(state, id)
    }
}

/// The width without a font system. Inline |T/|A icons take their width.
fn approximate_widest_line_width(source: &FrameText, markup: Option<&str>) -> f32 {
    let size = source.font_size;
    let Some(markup) = markup else {
        return approximate_text_width(&source.text, size);
    };
    let metrics = source.face().icon_metrics();
    crate::render::inline_markup::widest_line_width(markup, (metrics, 0.0), |_, piece| {
        approximate_text_width(piece, size)
    })
}

fn state_fonts(state: &LuaState) -> Option<Rc<RefCell<WowFontSystem>>> {
    let app = state.app_data::<crate::lua_api::env::WowLuaAppData>()?;
    app.font_system.clone()
}

/// The measured text with its escapes, when it holds an inline icon.
fn frame_inline_icon_markup(state: &LuaState, id: u64) -> Option<String> {
    let sim = borrow_state(state).expect("sim state should exist");
    let frame = sim.widgets.get(id)?;
    let measurement_frame = text_measurement_frame(&sim, frame);
    frame_text_value(&sim, measurement_frame, false)
        .filter(|text| crate::render::inline_markup::has_inline_icons(text))
}

/// Measures caller text in this font string's font, without touching its own text.
/// INFERRED: Lua 5.1 string arguments accept numbers in their string form.
/// Retail/PTR/Forever SimpleFontStringAPIDocumentation.lua:412.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) fn get_unbounded_string_width_for_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = stack_val(state, 2);
    let text = match value {
        Val::Num(_) => format!("{value}"),
        _ => <String as crate::lua_bridge::FromStack>::from_stack(state, 2)?,
    };
    let text = crate::render::strip_wow_markup(&text);
    let source = frame_text_measurement(state, id);
    let width = match state_fonts(state) {
        Some(fonts) => fonts.borrow_mut().measure_text_width(&text, &source.face()),
        None => approximate_text_width(&text, source.font_size),
    };
    let width = f64::from(width) * frame_text_scale_value(state, id);
    state.push(Val::Num(width));
    Ok(1)
}

fn text_screen(sim: &SimState) -> TextScreen {
    TextScreen {
        px_per_unit: sim.px_per_unit(),
        window: (sim.physical_screen_width, sim.physical_screen_height),
    }
}

fn stored_string_height(state: &LuaState, id: u64) -> Option<f64> {
    let sim = borrow_state(state).expect("sim state should exist");
    sim.widgets.get(id)?.stored_string_height(text_screen(&sim))
}

fn stored_or_measured_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f64 {
    stored_string_height(state, id).unwrap_or_else(|| measure_text_height(state, id, wrap_width))
}

/// The string height of `id`. A FontString keeps it until its next clear
/// (answer 286 a); reading it resolves no rectangle.
fn read_string_height(state: &LuaState, id: u64) -> LuaResult<f64> {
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

/// `GetHeight` and `GetSize` of a FontString without a rectangle measure its
/// text, and the string height stays stored (answer 286 a, case 2).
pub(crate) fn keep_unresolved_string_height(state: &LuaState, id: u64) -> LuaResult<()> {
    let measures = borrow_state(state)?.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == WidgetType::FontString && frame.height_is_text_auto
    });
    if measures {
        read_string_height(state, id)?;
    }
    Ok(())
}

/// A new line limit changes no stored height and no resolved rectangle. Before
/// the resolve the automatic height is not measured natively, so it follows.
fn refresh_unresolved_height(state: &mut LuaState, id: u64) {
    let resolved = borrow_state(state)
        .is_ok_and(|sim| sim.widgets.get(id).is_some_and(|frame| frame.rect_valid));
    if !resolved && stored_string_height(state, id).is_none() {
        refresh_after_measurement_input_change(state, id, MeasurementInputChange::WrapWidth);
    }
}

fn measure_text_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f64 {
    let wrap = wrap_before_text_scale(state, id, wrap_width);
    MeasuredText::of(state, id).height(state, wrap)
}

/// The spacing that the height of the text of `frame` is measured with, and the
/// factor of the result. A pixel line holds the text scale; an exact string
/// height has none (answer 216 d).
fn string_height_terms(frame: &crate::widget::Frame) -> (f32, f64) {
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
fn has_written_text(sim: &SimState, frame: &crate::widget::Frame) -> bool {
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
fn wrap_before_text_scale(state: &LuaState, id: u64, width: Option<f32>) -> Wrap {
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
pub(crate) fn refresh_text_after_display_change(state: &mut LuaState) {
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

/// Return FontString-local width; R88d verifies native cached width is divided by FontString scale.
/// Text that `SetWidth` and a line limit cut has the width of its "..." copy.
pub(super) fn get_string_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let cut = truncation::cut_text_width(state, id);
    let width = cut.unwrap_or_else(|| measure_text_width(state, id));
    state.push(Val::Num(width));
    Ok(1)
}

/// Return FontString-local height; R88d verifies native cached height is divided by FontString scale.
pub(super) fn get_string_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let height = read_string_height(state, id)?;
    state.push(Val::Num(height));
    Ok(1)
}

fn text_measurement_wrap_width(state: &LuaState, id: u64) -> LuaResult<Option<f32>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .and_then(|frame| resolve_text_wrap_width(&sim, frame)))
}

fn resolve_text_wrap_width(sim: &SimState, frame: &crate::widget::Frame) -> Option<f32> {
    constrained_text_width(sim, frame).filter(|&width| frame.word_wrap && width > 0.0)
}

/// The width the text of `frame` is laid out in; none when the text sets it.
fn constrained_text_width(sim: &SimState, frame: &crate::widget::Frame) -> Option<f32> {
    crate::render::single_line::constrained_width(frame, || {
        let size = (sim.screen_width, sim.screen_height);
        crate::layout::compute_frame_rect(&sim.widgets, frame.id, size.0, size.1).width
    })
}

pub(super) fn get_text_width(state: &mut LuaState) -> LuaResult<u32> {
    get_string_width(state)
}

pub(super) fn get_text_height(state: &mut LuaState) -> LuaResult<u32> {
    get_string_height(state)
}

pub(super) fn get_content_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if is_simple_html_frame(state, id) {
        let height = simple_html::measure_document_height(state, id);
        state.push(Val::Num(height as f64));
        return Ok(1);
    }
    let has_text = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|frame| frame_text_value(&sim, frame, true))
            .is_some_and(|text| !text.is_empty())
    };
    let height = if has_text {
        let wrap_width = resolved_frame_width(state, id);
        measure_text_height(state, id, (wrap_width > 0.0).then_some(wrap_width))
    } else {
        0.0
    };
    state.push(Val::Num(height));
    Ok(1)
}

pub(super) fn get_text_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_text_readable(state, id)?;
    let text = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|frame| frame.text.clone().or_else(|| frame.text_stripped.clone()))
    };
    let data = if is_simple_html_frame(state, id) {
        build_simple_html_text_data(state, id, text)
    } else {
        create_table(state)
    };
    state.push(data);
    Ok(1)
}

pub(super) fn get_line_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let ppu = sim.px_per_unit();
    let height = sim
        .widgets
        .get(id)
        .map(|frame| reported_line_height(frame, ppu))
        .unwrap_or(0.0);
    drop(sim);
    state.push(Val::Num(height));
    Ok(1)
}

/// The line height in UI units: the rounded face height, or with exact line
/// heights the font height itself, without the text scale (answer 211).
fn reported_line_height(frame: &crate::widget::Frame, ppu: f32) -> f64 {
    if frame.font_string_exact_line_height {
        return frame.font_size as f64;
    }
    let rule = frame.measured_line_rule(ppu);
    let height = line_height(frame.font_size, rule).unwrap_or(0.0);
    height as f64 * frame.text_scale.max(0.0)
}

/// `GetNumLines` reports no more (answer 203 (c)).
const MAX_REPORTED_LINES: usize = 1024;

pub(super) fn get_num_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(props) = read_line_count_props(state, id)? else {
        state.push(Val::Num(0.0));
        return Ok(1);
    };
    let line_count = if props.has_text {
        count_lines(state, id, &props).min(MAX_REPORTED_LINES)
    } else {
        0
    };
    state.push(Val::Num(line_count as f64));
    Ok(1)
}

/// The lines the text of `id` wraps into at `wrap_width`, the drawn and the
/// cut ones.
fn wrapped_line_count(state: &LuaState, id: u64, wrap_width: Option<f32>) -> usize {
    let Ok(Some(props)) = read_line_count_props(state, id) else {
        return 0;
    };
    let props = LineCountProps {
        wrap_width,
        breaks: cosmic_text::Wrap::WordOrGlyph,
        ..props
    };
    count_lines(state, id, &props)
}

/// The lines the text of `id` wraps into.
fn count_lines(state: &LuaState, id: u64, props: &LineCountProps) -> usize {
    let source = frame_text_measurement(state, id);
    let markup = frame_inline_icon_markup(state, id);
    if source.text.is_empty() && markup.is_none() {
        // A line counts before its content is read (answer 419).
        return 1;
    }
    // The count holds the cut lines too.
    let wrap = Wrap {
        max_lines: 0,
        ..wrap_before_text_scale(state, id, props.wrap_width)
    };
    let Some(fonts) = state_fonts(state) else {
        return approximate_text_layout(&source.text, source.font_size, wrap, 0.0, source.rule).1;
    };
    let (mut fonts, face) = (fonts.borrow_mut(), source.face());
    match (markup, wrap.width) {
        (Some(markup), _) => fonts
            .lay_out_markup(&markup, &face, (wrap, props.breaks))
            .map_or(0, |block| block.lines.len()),
        (None, Some(width)) if props.breaks == cosmic_text::Wrap::Glyph => {
            fonts.letter_extent(&source.text, &face, width).1
        }
        (None, _) => fonts.measure_text_layout(&source.text, &face, wrap, 0.0).1,
    }
}

fn read_line_count_props(state: &LuaState, id: u64) -> LuaResult<Option<LineCountProps>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    // Word wrap off does not stop the line counter of a FontString.
    let wrap_width = match frame.widget_type {
        WidgetType::FontString => constrained_text_width(&sim, frame).filter(|&width| width > 0.0),
        _ => resolve_text_wrap_width(&sim, frame),
    };
    Ok(Some(LineCountProps {
        has_text: has_written_text(&sim, frame),
        wrap_width,
        breaks: if frame.word_wrap {
            cosmic_text::Wrap::WordOrGlyph
        } else {
            cosmic_text::Wrap::Glyph
        },
    }))
}

#[cfg(test)]
mod tests;
