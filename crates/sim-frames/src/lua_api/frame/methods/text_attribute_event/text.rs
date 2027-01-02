//! Text-related RustFn methods: SetText, GetText, font, color, justification, wrapping.

use sim_base::lua_api::frame::methods::text_attribute_event::text::FrameText;
pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::text::MeasurementInputChange;
use sim_base::lua_api::frame::methods::text_attribute_event::text::approximate_widest_line_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::constrained_text_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::frame_inline_icon_markup;
use sim_base::lua_api::frame::methods::text_attribute_event::text::frame_text_measurement;
use sim_base::lua_api::frame::methods::text_attribute_event::text::frame_text_scale_value;
pub(super) use sim_base::lua_api::frame::methods::text_attribute_event::text::frame_text_value;
use sim_base::lua_api::frame::methods::text_attribute_event::text::has_written_text;
use sim_base::lua_api::frame::methods::text_attribute_event::text::measure_text_height;
pub(super) use sim_base::lua_api::frame::methods::text_attribute_event::text::measure_text_width;
pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::text::refresh_after_measurement_input_change;
pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::text::refresh_text_measurements;
use sim_base::lua_api::frame::methods::text_attribute_event::text::resolve_text_wrap_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::resolved_frame_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::state_fonts;
use sim_base::lua_api::frame::methods::text_attribute_event::text::stored_string_height;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::frame::methods::text_attribute_event::text::string_height_terms;
use sim_base::lua_api::frame::methods::text_attribute_event::text::text_follows;
use sim_base::lua_api::frame::methods::text_attribute_event::text::text_measurement_frame;
use sim_base::lua_api::frame::methods::text_attribute_event::text::text_measurement_wrap_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::text_screen;
pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::text::update_auto_text_width;
use sim_base::lua_api::frame::methods::text_attribute_event::text::wrap_before_text_scale;
mod formatting;
#[cfg(not(feature = "client-wrath"))]
pub(super) mod letters;
pub mod metrics;
mod raw_size;
pub mod simple_html;
mod simple_html_style;
pub mod style;
mod truncation;
mod update;
pub(crate) use raw_size::font_string_raw_size;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) use style::get_smooth_scaling;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(super) use style::set_desaturate_embedded_textures;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) use style::set_smooth_scaling;
pub(super) use style::{get_scale_animation_mode, set_scale_animation_mode};
use update::{store_fontstring_text, update_text_frame};

pub(super) use formatting::{
    apply_default_text, get_font, get_font_height, get_font_object, get_unbounded_string_width,
    get_wrapped_width, set_font, set_font_height, set_font_object, set_font_objects_to_try,
    set_formatted_text, set_text_height, set_text_to_fit, try_apply_default_text,
};
use metrics::approximate_text_layout;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use metrics::approximate_text_width;
pub(super) use style::can_non_space_wrap;
pub(super) use style::can_word_wrap;
pub(super) use style::get_hyperlink_format;
pub(super) use style::get_hyperlinks_enabled;
pub(super) use style::get_indented_word_wrap;
pub(super) use style::get_justify_h;
pub(super) use style::get_justify_v;
pub(super) use style::get_shadow_color;
pub(super) use style::get_shadow_offset;
pub(super) use style::get_text_color;
pub(super) use style::get_text_scale;
pub(super) use style::get_word_wrap;
pub(super) use style::set_fixed_color;
pub(super) use style::set_hyperlink_format;
pub(super) use style::set_hyperlinks_enabled;
pub(super) use style::set_indented_word_wrap;
pub(super) use style::set_justify_h;
pub(super) use style::set_justify_v;
pub(super) use style::set_non_space_wrap;
pub(super) use style::set_shadow_color;
pub(super) use style::set_shadow_offset;
pub(super) use style::set_text_color;
pub(super) use style::set_text_scale;
pub(super) use style::set_word_wrap;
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
use crate::render::font::line_height;
use crate::render::indented_wrap::Wrap;
use crate::render::single_line::fitted_extent;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use simple_html::build_simple_html_text_data;
pub(in crate::lua_api::frame::methods) use simple_html::is_simple_html_frame;
pub(in crate::lua_api::frame::methods) use simple_html_style::{
    get_spacing as get_simple_html_spacing, set_spacing as set_simple_html_spacing,
    update_linked_styles,
};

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

pub fn set_frame_text_value(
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

#[inline]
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
    // VERIFIED (clean-room answer 684, Retail and Forever): an empty text of a
    // FontString or a Button reads nil. EditBox and SimpleHTML are not covered.
    let empty_is_nil =
        crate::client_profile::ACTIVE.shares_retail_12_api() && !is_editbox && !use_stripped;
    let text = frame
        .and_then(|f| frame_text_value(&sim, f, use_stripped))
        .filter(|text| !(empty_is_nil && text.is_empty()));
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
pub fn set_text_byte_limit(state: &mut LuaState) -> LuaResult<u32> {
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

/// Return FontString-local width; R88d verifies native cached width is divided by FontString scale.
pub(super) fn get_string_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let width = read_string_width(state, id)?;
    state.push(Val::Num(width));
    Ok(1)
}

/// The string width of `id`. A FontString keeps it until its next clear, like the height. Text
/// that `SetWidth` and a line limit cut has the width of its "..." copy.
fn read_string_width(state: &LuaState, id: u64) -> LuaResult<f64> {
    let stored = {
        let sim = borrow_state(state)?;
        let screen = text_screen(&sim);
        let frame = sim.widgets.get(id);
        frame.and_then(|frame| frame.stored_string_width(screen))
    };
    if let Some(width) = stored {
        return Ok(width);
    }
    let cut = truncation::cut_text_width(state, id);
    let width = cut.unwrap_or_else(|| measure_text_width(state, id));
    let mut sim = borrow_state_mut(state)?;
    let screen = text_screen(&sim);
    if let Some(frame) = sim.widgets.get_mut(id)
        && frame.widget_type == WidgetType::FontString
    {
        frame.store_string_width(screen, width);
    }
    Ok(width)
}

/// Return FontString-local height; R88d verifies native cached height is divided by FontString scale.
pub(super) fn get_string_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let height = read_string_height(state, id)?;
    state.push(Val::Num(height));
    Ok(1)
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
