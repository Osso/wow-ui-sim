//! Tooltip line and layout methods.

use super::super::shared::{opt_f32, opt_string, val_to_bool, val_to_f64};
use super::content::fire_tooltip_script;
use super::line_frames::{
    find_existing_tooltip_line_id, line_color_segments, normal_font_color, sync_tooltip_line_frame,
    table_array_get, write_left_row_text,
};
use super::sizing::{refresh_tooltip_geometry, size_tooltip_on_native_trigger};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, ensure_not_fully_locked_down,
    frame_id_from_stack, frame_id_from_stack_unrestricted, frame_ref, table_get, val_to_shown_text,
};
use crate::lua_api::tooltip::{TooltipLine, inferred, rows_have_geometry};
use crate::lua_bridge::{IntoStack, stack_val};
use crate::render::{PluralWords, choose_plural_words};
use crate::widget::{TextSegment, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn clear_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    clear_tooltip(state, id)?;
    Ok(0)
}

/// Hides the health bar, removes the rows and the content, then runs `OnTooltipCleared` if there
/// were rows. VERIFIED on Retail (cleanroom-187), Mists and Forever (clean room answer 343).
pub fn clear_tooltip(state: &mut LuaState, id: u64) -> LuaResult<()> {
    super::health_bar::hide_health_bar(state, id)?;
    if clear_rows(state, id)? {
        fire_tooltip_script(state, id, "OnTooltipCleared");
    }
    Ok(())
}

/// Returns whether the tooltip had rows.
fn clear_rows(state: &LuaState, id: u64) -> LuaResult<bool> {
    let wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    let mut sim = borrow_state_mut(state)?;
    let had_lines = sim.tooltips.get(&id).is_some_and(|td| !td.lines.is_empty());
    let line_ids = {
        let td = sim.tooltips.entry(id).or_default();
        let active_line_count = td.lines.len();
        let line_ids: Vec<u64> = if forever {
            td.left_line_ids
                .iter()
                .take(active_line_count)
                .chain(td.right_line_ids.iter().take(active_line_count))
                .copied()
                .collect()
        } else {
            td.left_line_ids
                .iter()
                .chain(&td.right_line_ids)
                .copied()
                .collect()
        };
        inferred::inferred_clear_lines_preserving_font_string_state(td, wrath);
        line_ids
    };
    clear_cached_tooltip_line_text(&mut sim, &line_ids);
    super::attachments::release_tooltip_attachments(&mut sim, id);
    if wrath {
        hide_wrath_tooltip_children(&mut sim, id, &line_ids);
    } else {
        reset_tooltip_lines(&mut sim, &line_ids);
    }
    refresh_tooltip_geometry(&mut sim, id);
    Ok(had_lines)
}

pub(super) fn reset_tooltip_lines(sim: &mut crate::lua_api::state::SimState, line_ids: &[u64]) {
    for &id in line_ids {
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            frame.visible = false;
            frame.width = 0.0;
            frame.word_wrap = false;
        }
        sim.widgets.mark_rect_dirty(id);
    }
}

fn hide_wrath_tooltip_children(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
    line_ids: &[u64],
) {
    reset_tooltip_lines(sim, line_ids);
    let Some(name) = sim.widgets.get(tooltip_id).and_then(|f| f.name.clone()) else {
        return;
    };
    let names = (1..=10)
        .map(|index| format!("{name}Texture{index}"))
        .chain(std::iter::once(format!("{name}StatusBar")));
    for name in names {
        if let Some(id) = sim.widgets.get_id_by_name(&name)
            && let Some(frame) = sim.widgets.get_mut_visual(id)
        {
            frame.visible = false;
        }
    }
}

pub(super) fn clear_cached_tooltip_line_text(
    sim: &mut crate::lua_api::state::SimState,
    line_ids: &[u64],
) {
    for &line_id in line_ids {
        if let Some(frame) = sim.widgets.get_mut_visual(line_id) {
            frame.text = None;
            frame.text_stripped = None;
            frame.text_segments.clear();
            frame.secret_text = false;
            frame.clear_string_height();
        }
    }
}

pub fn add_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let args = line_args(state)?;
    add_row(state, id, args)
}

/// The text of an argument, and whether it was a secret value. The client reads a row text
/// only from a string or a number (clean room answer 245).
fn text_argument(state: &LuaState, index: i32) -> LuaResult<(Option<String>, bool)> {
    use crate::lua_api::frame::methods::secret_origin::unwrap_input;
    let (value, secret) = unwrap_input(state, stack_val(state, index))?;
    let text = match value {
        number @ Val::Num(_) => Some(number.to_string()),
        value => val_to_shown_text(state, value),
    };
    Ok((text, secret))
}

/// The FontString of a line holds its text, so it also holds the secrecy of the text.
pub(crate) fn set_line_secret_origin(
    state: &LuaState,
    id: u64,
    right: bool,
    index: usize,
    secret: bool,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let line_id = sim.tooltips.get(&id).and_then(|tooltip| {
        let ids = if right {
            &tooltip.right_line_ids
        } else {
            &tooltip.left_line_ids
        };
        ids.get(index - 1).copied()
    });
    if let Some(line) = line_id.and_then(|line_id| sim.widgets.get_mut(line_id)) {
        line.secret_text = secret;
    }
    Ok(())
}

/// Adds prepared rows below the present rows.
pub fn append_rows(
    state: &mut LuaState,
    id: u64,
    lines: Vec<crate::lua_api::tooltip::TooltipLine>,
) -> LuaResult<()> {
    for mut line in lines {
        line.choose_words();
        line.left_segments = super::text_markup::presentation_segments(state, &line.left_text);
        if let Some(text) = &line.right_text {
            line.right_segments = super::text_markup::presentation_segments(state, text);
        }
        let line_index = next_tooltip_line_index(state, id);
        let double = line.right_text.is_some();
        let mut sim = borrow_state_mut(state)?;
        sim.tooltips.entry(id).or_default().lines.push(line);
        drop(sim);
        write_row_frames(state, id, line_index, double)?;
        invalidate_tooltip_line_layout(&mut *borrow_state_mut(state)?, id);
    }
    Ok(())
}

/// Register the SetText title before later rows can anchor to it.
pub(crate) fn sync_tooltip_title(state: &mut LuaState, id: u64) -> LuaResult<()> {
    if native_sizing_timing() {
        return write_row_frames(state, id, 1, false);
    }
    super::rows::sync_replaced_rows(state, id)
}

/// Write the content of a row to its FontStrings. A row without right text also empties
/// the right FontString that an earlier row left.
pub(super) fn write_row_frames(
    state: &mut LuaState,
    id: u64,
    index: usize,
    double: bool,
) -> LuaResult<()> {
    show_reused_tooltip_line(state, id, false, index)?;
    if double || find_existing_tooltip_line_id(state, id, true, index).is_some() {
        show_reused_tooltip_line(state, id, true, index)?;
    }
    Ok(())
}

pub(super) fn show_reused_tooltip_line(
    state: &mut LuaState,
    id: u64,
    right: bool,
    index: usize,
) -> LuaResult<()> {
    let line = sync_tooltip_line_frame(state, id, right, index)?;
    if native_sizing_timing()
        && let Some(line_id) = line
    {
        show_row_with_text(&mut *borrow_state_mut(state)?, line_id);
    }
    Ok(())
}

/// A row is shown only while it has text. A row that appears takes up the layout that waited
/// while it was hidden: an image beside it has no place without it.
pub(super) fn show_row_with_text(sim: &mut crate::lua_api::state::SimState, line_id: u64) {
    let Some(frame) = sim.widgets.get_mut_visual(line_id) else {
        return;
    };
    let visible = frame.text.as_ref().is_some_and(|text| !text.is_empty());
    let appears = visible && !frame.visible;
    // No `show_order`: the tooltip draws its row texts itself.
    frame.visible = visible;
    if appears {
        sim.widgets.wake_deferred_roots_in_subtree(line_id);
    }
    sim.widgets.mark_rect_dirty(line_id);
}

pub fn add_double_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let args = double_line_args(state)?;
    add_row(state, id, args)
}

/// Whether a line of the data has a row.
pub(super) fn has_text(left: &str, right: Option<&str>) -> bool {
    !left.is_empty() || right.is_some_and(|text| !text.is_empty())
}

/// The one row function of `AddLine` and `AddDoubleLine`. Without text on both sides it
/// does nothing (clean room answer 245: VERIFIED on Forever, Retail and PTR, INFERRED on
/// Wrath, Mists, Era and Anniversary).
fn add_row(state: &mut LuaState, id: u64, args: RowArgs) -> LuaResult<u32> {
    let (left_secret, right_secret) = (args.left_secret, args.right_secret);
    if !has_text(&args.left_text, args.right_text.as_deref()) {
        return Ok(0);
    }
    let line_index = next_tooltip_line_index(state, id);
    let left_segments = processing_line_color_segments(
        state,
        id,
        line_index,
        "leftText",
        &args.left_text,
        "leftColorSegments",
        args.left_color,
    );
    let right_segments = processing_right_line_color_segments(state, id, line_index, &args);
    let is_double = args.is_double;
    push_tooltip_row(state, id, args, left_segments, right_segments)?;
    write_row_frames(state, id, line_index, is_double)?;
    set_line_secret_origin(state, id, false, line_index, left_secret)?;
    if is_double {
        set_line_secret_origin(state, id, true, line_index, right_secret)?;
    }
    invalidate_tooltip_line_layout(&mut *borrow_state_mut(state)?, id);
    Ok(0)
}

/// The offset of the left text, read as a float without clamping; absent means zero (WM84
/// section 3; clean room answer 336: VERIFIED on Retail, PTR, Forever and Mists, INFERRED on Era
/// and Anniversary).
fn explicit_row_inset(state: &mut LuaState, index: i32) -> f32 {
    if rows_have_geometry() {
        opt_f32(state, index).unwrap_or(0.0)
    } else {
        0.0
    }
}

struct RowArgs {
    left_text: String,
    left_secret: bool,
    right_text: Option<String>,
    right_secret: bool,
    left_color: (f32, f32, f32),
    right_color: (f32, f32, f32),
    wrap: bool,
    explicit_inset: f32,
    /// `AddDoubleLine` also shows the right FontString.
    is_double: bool,
}

/// The color in the three arguments from `first`; an absent part keeps the default.
fn color_args(state: &LuaState, first: i32, default: (f32, f32, f32)) -> (f32, f32, f32) {
    (
        opt_f32(state, first).unwrap_or(default.0),
        opt_f32(state, first + 1).unwrap_or(default.1),
        opt_f32(state, first + 2).unwrap_or(default.2),
    )
}

fn line_args(state: &mut LuaState) -> LuaResult<RowArgs> {
    let (left_text, left_secret) = text_argument(state, 2)?;
    let default_color = normal_font_color(state);
    let left_color = color_args(state, 3, default_color);
    Ok(RowArgs {
        left_text: left_text.unwrap_or_default(),
        left_secret,
        right_text: None,
        right_secret: false,
        left_color,
        right_color: (1.0, 1.0, 1.0),
        wrap: val_to_bool(stack_val(state, 6)),
        explicit_inset: explicit_row_inset(state, 7),
        is_double: false,
    })
}

fn double_line_args(state: &mut LuaState) -> LuaResult<RowArgs> {
    let (left_text, left_secret) = text_argument(state, 2)?;
    let (right_text, right_secret) = text_argument(state, 3)?;
    let default_color = normal_font_color(state);
    let left_color = color_args(state, 4, default_color);
    let right_color = color_args(state, 7, left_color);
    let requested_wrap = val_to_bool(stack_val(state, 10));
    let has_right_text = right_text.as_deref().is_some_and(|text| !text.is_empty());
    let wrap = requested_wrap && !has_right_text;
    Ok(RowArgs {
        left_text: left_text.unwrap_or_default(),
        left_secret,
        right_text,
        right_secret,
        left_color,
        right_color,
        wrap,
        explicit_inset: explicit_row_inset(state, 11),
        is_double: true,
    })
}

fn processing_right_line_color_segments(
    state: &mut LuaState,
    tooltip_id: u64,
    line_index: usize,
    args: &RowArgs,
) -> Vec<TextSegment> {
    args.right_text
        .as_deref()
        .map(|text| {
            processing_line_color_segments(
                state,
                tooltip_id,
                line_index,
                "rightText",
                text,
                "rightColorSegments",
                args.right_color,
            )
        })
        .unwrap_or_default()
}

fn push_tooltip_row(
    state: &mut LuaState,
    tooltip_id: u64,
    args: RowArgs,
    left_segments: Vec<TextSegment>,
    right_segments: Vec<TextSegment>,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let td = sim.tooltips.entry(tooltip_id).or_default();
    let inset = args.explicit_inset + td.extra_inset;
    td.store_row_inset(inset);
    let mut line = TooltipLine {
        left_text: args.left_text,
        left_color: args.left_color,
        left_segments,
        right_text: args.right_text,
        right_color: args.right_color,
        right_segments,
        wrap: args.wrap,
        attachments: Vec::new(),
        inset,
    };
    line.choose_words();
    td.lines.push(line);
    Ok(())
}

fn native_sizing_timing() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    )
}

/// Only `Show`, `SetPadding` and `AppendText` size a tooltip (clean room answer 340: VERIFIED on
/// Retail and Forever).
fn invalidate_tooltip_line_layout(sim: &mut crate::lua_api::state::SimState, id: u64) {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        sim.widgets.mark_rect_dirty(id);
    } else {
        refresh_tooltip_geometry(sim, id);
    }
}

pub fn num_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_tooltip = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .is_some_and(|frame| frame.widget_type == WidgetType::GameTooltip)
    };
    if !is_tooltip {
        return crate::lua_api::frame::methods::text_attribute_event::get_text_num_lines(state);
    }
    let line_count = {
        let sim = borrow_state(state)?;
        sim.tooltips.get(&id).map(|td| td.lines.len()).unwrap_or(0)
    };
    (line_count as f64).into_stack(state)
}

fn next_tooltip_line_index(state: &mut LuaState, tooltip_id: u64) -> usize {
    borrow_state(state)
        .ok()
        .and_then(|sim| sim.tooltips.get(&tooltip_id).map(|td| td.lines.len() + 1))
        .unwrap_or(1)
}

fn processing_line_color_segments(
    state: &mut LuaState,
    tooltip_id: u64,
    line_index: usize,
    text_key: &str,
    text: &str,
    segment_key: &str,
    color: (f32, f32, f32),
) -> Vec<TextSegment> {
    let chosen = choose_plural_words(text);
    if native_sizing_timing() {
        return super::text_markup::presentation_segments(state, &chosen);
    }
    // The data of these clients keeps the colors beside the text, not in it.
    let supplied = processing_tooltip_line(state, tooltip_id, line_index, text_key, text)
        .map(|line| line_color_segments(state, line, segment_key, color))
        .unwrap_or_default();
    if supplied.is_empty() {
        super::text_markup::presentation_segments(state, &chosen)
    } else {
        supplied
    }
}

fn processing_tooltip_line(
    state: &mut LuaState,
    tooltip_id: u64,
    line_index: usize,
    text_key: &str,
    text: &str,
) -> Option<Val> {
    let tooltip = frame_ref(state, tooltip_id).ok()?;
    let processing_info = table_get(state, tooltip, "processingInfo");
    let tooltip_data = table_get(state, processing_info, "tooltipData");
    let lines = table_get(state, tooltip_data, "lines");
    processing_tooltip_line_at(state, lines, line_index, text_key, text)
        .or_else(|| find_processing_tooltip_line(state, lines, text_key, text))
}

fn processing_tooltip_line_at(
    state: &mut LuaState,
    lines: Val,
    line_index: usize,
    text_key: &str,
    text: &str,
) -> Option<Val> {
    let line = table_array_get(state, lines, line_index as i64);
    processing_line_text_matches(state, line, text_key, text).then_some(line)
}

fn find_processing_tooltip_line(
    state: &mut LuaState,
    lines: Val,
    text_key: &str,
    text: &str,
) -> Option<Val> {
    let mut index = 1;
    loop {
        let line = table_array_get(state, lines, index);
        if !matches!(line, Val::Table(_)) {
            return None;
        }
        if processing_line_text_matches(state, line, text_key, text) {
            return Some(line);
        }
        index += 1;
    }
}

fn processing_line_text_matches(
    state: &mut LuaState,
    line: Val,
    text_key: &str,
    text: &str,
) -> bool {
    let line_text = table_get(state, line, text_key);
    val_to_shown_text(state, line_text).as_deref() == Some(text)
}

pub fn set_custom_line_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let spacing = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    let tooltip = sim.tooltips.entry(id).or_default();
    tooltip.line_spacing = Some(spacing);
    tooltip.anchored_left_lines = 0;
    invalidate_tooltip_line_layout(&mut sim, id);
    Ok(0)
}

pub fn get_custom_line_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .tooltips
        .get(&id)
        .and_then(|td| td.line_spacing)
        .map(|s| s as f64);
    drop(sim);
    match v {
        Some(spacing) => spacing.into_stack(state),
        None if native_sizing_timing() => Ok(0),
        None => 0.0_f64.into_stack(state),
    }
}

pub(super) const GET_MINIMUM_WIDTH_USAGE: &str =
    "Usage: local width, forced = self:GetMinimumWidth()";
pub(super) const ADD_FONT_STRINGS_USAGE: &str =
    "Usage: self:AddFontStrings(leftFontString, rightFontString)";

pub(super) fn require_tooltip_method_receiver(
    state: &LuaState,
    index: i32,
    method_name: &str,
    usage: &str,
) -> LuaResult<u64> {
    require_tooltip_object(
        state,
        index,
        Some(method_name),
        usage,
        WidgetType::GameTooltip,
    )
}

pub(super) fn require_font_string_argument(
    state: &LuaState,
    index: i32,
    usage: &str,
) -> LuaResult<u64> {
    require_tooltip_object(state, index, None, usage, WidgetType::FontString)
}

pub(super) fn require_tooltip_argument(
    state: &LuaState,
    index: i32,
    usage: &str,
) -> LuaResult<u64> {
    require_tooltip_object(state, index, None, usage, WidgetType::GameTooltip)
}

fn require_tooltip_object(
    state: &LuaState,
    index: i32,
    method_name: Option<&str>,
    usage: &str,
    expected_type: WidgetType,
) -> LuaResult<u64> {
    let value = stack_val(state, index);
    if matches!(value, Val::Nil) {
        return Err(runtime_error(usage));
    }
    let id = frame_id_from_stack_unrestricted(state, index).map_err(|_| {
        inferred::inferred_bad_self_error(method_name, usage, frame_conversion_reason(value))
    })?;
    ensure_not_fully_locked_down(state, id).map_err(|error| {
        inferred::inferred_bad_self_error(method_name, usage, &error.to_string())
    })?;
    crate::c_api::unit_aura_access::ensure_script_object_accessible(state, id).map_err(
        |error| inferred::inferred_bad_self_error(method_name, usage, &error.to_string()),
    )?;

    let actual_type = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).map(|frame| frame.widget_type)
    };
    let Some(actual_type) = actual_type else {
        return Err(inferred::inferred_bad_self_error(
            method_name,
            usage,
            "Attempt to find 'this' in non-framescript object",
        ));
    };
    if actual_type != expected_type {
        return Err(inferred::inferred_bad_self_error(
            method_name,
            usage,
            "Wrong object type for function",
        ));
    }
    Ok(id)
}

fn frame_conversion_reason(value: Val) -> &'static str {
    match value {
        Val::Table(_) => "Attempt to find 'this' in non-framescript object",
        _ => "Attempt to find 'this' in non-table object (used '.' instead of ':' ?)",
    }
}

pub fn set_minimum_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let width = val_to_f64(stack_val(state, 2)) as f32;
    let force = val_to_bool(stack_val(state, 3));
    let mut sim = borrow_state_mut(state)?;
    let tooltip = sim.tooltips.entry(id).or_default();
    tooltip.min_width = width;
    tooltip.force_min_width = force;
    invalidate_tooltip_line_layout(&mut sim, id);
    Ok(0)
}

pub fn get_minimum_width(state: &mut LuaState) -> LuaResult<u32> {
    // Keep the pre-lane one-result behavior on profiles without Retail R88n.7 evidence.
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        let id = frame_id_from_stack(state, 1)?;
        let width = {
            let sim = borrow_state(state)?;
            sim.tooltips
                .get(&id)
                .map(|tooltip| tooltip.min_width as f64)
                .unwrap_or(0.0)
        };
        return width.into_stack(state);
    }

    let id = require_tooltip_method_receiver(state, 1, "GetMinimumWidth", GET_MINIMUM_WIDTH_USAGE)?;
    // R88n.7's conditional result secrecy and diagnostic/access-state changes
    // depend on runtime state that the simulator does not currently represent.
    let (width, forced) = borrow_state(state)?
        .tooltips
        .get(&id)
        .map(|tooltip| (tooltip.min_width, tooltip.force_min_width))
        .unwrap_or((0.0, false));
    state.push(Val::Num(width as f64));
    state.push(Val::Bool(forced));
    Ok(2)
}

pub fn set_allow_show_with_no_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    sim.tooltips.entry(id).or_default().allow_show_with_no_lines = value;
    refresh_tooltip_geometry(&mut sim, id);
    Ok(0)
}

pub fn set_custom_word_wrap_min_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let width = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    sim.tooltips
        .entry(id)
        .or_default()
        .custom_word_wrap_min_width = Some(width);
    sim.tooltips.entry(id).or_default().anchored_left_lines = 0;
    invalidate_tooltip_line_layout(&mut sim, id);
    Ok(0)
}

pub fn set_shrink_to_fit_wrapped(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    sim.tooltips.entry(id).or_default().shrink_to_fit_wrapped = value;
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        refresh_tooltip_geometry(&mut sim, id);
    }
    Ok(0)
}

pub fn get_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let spell_id = borrow_state(state)?
        .tooltips
        .get(&id)
        .and_then(|td| td.spell_id);
    if let Some(spell_id) = spell_id {
        let name = resolve_tooltip_spell_name(spell_id);
        let name = create_string(state, &name);
        state.push(name);
        state.push(Val::Num(f64::from(spell_id)));
    } else if crate::client_profile::ACTIVE.shares_retail_12_api() {
        state.push(Val::Nil);
        state.push(Val::Nil);
    } else {
        // The original clients return zero values with no spell.
        return Ok(0);
    }
    Ok(2)
}

fn resolve_tooltip_spell_name(spell_id: u32) -> String {
    crate::spell_lookup::get_spell_name(spell_id)
        .map(str::to_string)
        .unwrap_or_else(|| format!("Spell {spell_id}"))
}

/// `IsUnit(unit)`: true while the tooltip shows this unit. INFERRED from the stock handler, which
/// reads it for the unit under the pointer (`Classic/GameTooltip.lua:499`; Wrath
/// `GameTooltip.xml:16`).
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub fn is_unit(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::missing_surface::tooltip_info::unit_guid;
    let id = frame_id_from_stack(state, 1)?;
    let shown = {
        let sim = borrow_state(state)?;
        sim.tooltips.get(&id).and_then(|tip| tip.unit_guid.clone())
    };
    let asked = opt_string(state, 2).and_then(|unit| unit_guid(state, &unit));
    state.push(Val::Bool(shown.is_some() && shown == asked));
    Ok(1)
}

pub fn get_unit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let unit = {
        let sim = borrow_state(state)?;
        sim.tooltips.get(&id).and_then(|td| {
            Some((
                td.unit_name.clone()?,
                td.unit_token.clone()?,
                td.unit_guid.clone()?,
            ))
        })
    };
    match unit {
        Some((name, token, guid)) => {
            let name = create_string(state, &name);
            let token = create_string(state, &token);
            let guid = create_string(state, &guid);
            state.push(name);
            state.push(token);
            state.push(guid);
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Nil);
            state.push(Val::Nil);
        }
    }
    Ok(3)
}

/// Each client but Wrath has four sides: the outer width has the `SetPadding` sides (clean room
/// answer 337), and the stock `GameTooltip_CalculatePadding` reads the height side.
pub fn set_padding(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let right = val_to_f64(stack_val(state, 2)) as f32;
    let bottom = val_to_f64(stack_val(state, 3)) as f32;
    let left = opt_f32(state, 4);
    let top = opt_f32(state, 5);
    let mut sim = borrow_state_mut(state)?;
    let tooltip = sim.tooltips.entry(id).or_default();
    tooltip.anchored_left_lines = 0;
    let padding = &mut tooltip.padding;
    padding[0] = right;
    if rows_have_geometry() {
        padding[1] = bottom;
        if let Some(left) = left {
            padding[2] = left;
        }
        if let Some(top) = top {
            padding[3] = top;
        }
    }
    size_tooltip_on_native_trigger(state, &mut sim, id);
    Ok(0)
}

pub fn get_padding(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let padding = sim
        .tooltips
        .get(&id)
        .map(|td| td.padding)
        .unwrap_or_default();
    drop(sim);
    let count = if rows_have_geometry() { 4 } else { 1 };
    for side in padding.into_iter().take(count) {
        (side as f64).into_stack(state)?;
    }
    Ok(count as u32)
}

pub fn clear_padding(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(td) = sim.tooltips.get_mut(&id) {
        td.padding = [0.0; 4];
        td.anchored_left_lines = 0;
    }
    // No layout: the size follows at the next one (clean room answer 340).
    sim.widgets.mark_rect_dirty(id);
    Ok(0)
}

pub fn append_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        return append_native_tooltip_text(state, id);
    }
    let text = opt_string(state, 2).unwrap_or_default();
    let last = next_tooltip_line_index(state, id).saturating_sub(2);
    if let Some(mut line) = shown_row(state, id, last)? {
        let text = choose_appended_words(&line.left_text, &text);
        line.left_text.push_str(&text);
        let segments = super::text_markup::presentation_segments(state, &line.left_text);
        if !segments.is_empty() {
            line.left_segments = segments;
        } else if !line.left_segments.is_empty() {
            // Supplied data keeps its colors beside the text.
            line.left_segments.push(TextSegment { text, color: None });
        }
        store_left_row(state, id, last, line)?;
    }
    let mut sim = borrow_state_mut(state)?;
    size_tooltip_on_native_trigger(state, &mut sim, id);
    Ok(0)
}

/// The words of an appended text. INFERRED: a number in the present text counts, because
/// the FontString gets the whole new text.
fn choose_appended_words(present: &str, appended: &str) -> String {
    let mut words = PluralWords::default();
    words.choose(present);
    words.choose(appended)
}

fn append_native_tooltip_text(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let (value, _) =
        crate::lua_api::frame::methods::secret_origin::unwrap_input(state, stack_val(state, 2))?;
    let suffix = match value {
        Val::Str(_) => val_to_shown_text(state, value),
        Val::Num(number) => Some(number.to_string()),
        _ => None,
    };
    let Some(suffix) = suffix else {
        return Err(super::owner::usage_error(
            state,
            id,
            "AppendText(\"text\")",
        )?);
    };
    // WM95 and answer 661, 21 (Forever): the first row, with the current text of its FontString.
    let Some(mut first) = shown_row(state, id, 0)? else {
        return Ok(0);
    };
    // INFERRED (clean room answer 238): a secret argument does not make line 1 secret, and a
    // secret line 1 stays secret. So the FontString keeps its `secret_text`.
    let suffix = choose_appended_words(&first.left_text, &suffix);
    first.left_text = emulate_append_text_utf8_cap(&first.left_text, &suffix);
    first.left_segments = super::text_markup::presentation_segments(state, &first.left_text);
    store_left_row(state, id, 0, first)?;
    let mut sim = borrow_state_mut(state)?;
    size_tooltip_on_native_trigger(state, &mut sim, id);
    Ok(0)
}

fn shown_row(state: &LuaState, id: u64, index: usize) -> LuaResult<Option<TooltipLine>> {
    let sim = borrow_state(state)?;
    let tooltip = sim.tooltips.get(&id).filter(|td| index < td.lines.len());
    Ok(tooltip.map(|td| td.shown_line(&sim.widgets, index)))
}

/// Replace the content of a row and write the text of its left FontString.
fn store_left_row(state: &mut LuaState, id: u64, index: usize, line: TooltipLine) -> LuaResult<()> {
    write_left_row_text(state, id, index + 1, &line)?;
    if let Some(tooltip) = borrow_state_mut(state)?.tooltips.get_mut(&id) {
        tooltip.lines[index] = line;
    }
    Ok(())
}

/// EMULATED: native WM95 caps at 255 payload bytes, even inside UTF-8.
/// Our text model stores String, so retain the largest complete-character prefix.
fn emulate_append_text_utf8_cap(current: &str, suffix: &str) -> String {
    let mut text = String::new();
    text.push_str(current.split('\0').next().unwrap_or_default());
    text.push_str(suffix.split('\0').next().unwrap_or_default());
    let mut end = text.len().min(255);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}
