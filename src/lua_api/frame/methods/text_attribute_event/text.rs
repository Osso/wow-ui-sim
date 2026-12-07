//! Text-related RustFn methods: SetText, GetText, font, color, justification, wrapping.

mod formatting;
mod metrics;
mod simple_html;
mod style;
#[cfg(feature = "retail-12-1-0")]
pub(super) use style::set_desaturate_embedded_textures;
#[cfg(feature = "retail-12-0-0")]
pub(super) use style::{get_scale_animation_mode, set_scale_animation_mode};
#[cfg(feature = "retail-12-0-5")]
pub(super) use style::{get_smooth_scaling, set_smooth_scaling};

pub(super) use formatting::{
    apply_default_text, get_font, get_font_height, get_font_object, get_unbounded_string_width,
    get_wrapped_width, is_truncated, scale_text_to_fit, set_font, set_font_height, set_font_object,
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

use super::helpers::val_to_f32;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, frame_id_from_stack, frame_ref,
    get_or_create_frame_fields, table_set,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, get_scripts_for_dispatch, protected_lua_pcall_state,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::widget::{Color, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use simple_html::{build_simple_html_text_data, is_simple_html_frame};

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
    height_is_text_auto: bool,
    height: f32,
}

struct LineCountProps {
    has_text: bool,
    wrap_width: Option<f32>,
    smooth_scaling: bool,
}

pub(super) fn set_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (value, secret) =
        crate::lua_api::frame::methods::secret_origin::unwrap_input(state, stack_val(state, 2))?;
    if cfg!(feature = "client-wowforever") && matches!(value, Val::Userdata(_)) {
        return Err(rilua::runtime_error("expected text, not userdata"));
    }
    let text = read_text_arg(state, value);
    // INFERRED: PTR shares Retail's recorded Text-aspect model.
    if secret && crate::lua_api::frame::methods::misc::secret::uses_recorded_secret_state() {
        mark_secret_text_aspect(state, id)?;
    }
    set_frame_text_value(state, id, text, secret)
}

fn mark_secret_text_aspect(state: &LuaState, id: u64) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| rilua::runtime_error("invalid frame"))?;
    if frame.prevent_secret_values {
        return Err(rilua::runtime_error("object prevents secret values"));
    }
    frame.explicit_secret_aspects |=
        crate::lua_api::frame::methods::misc::secret::TEXT_SECRET_ASPECT;
    Ok(())
}

pub(crate) fn set_frame_text_value(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    secret: bool,
) -> LuaResult<u32> {
    let text = truncate_editbox_text(state, id, text)?;
    mark_initial_empty_editbox_write(state, id, &text)?;
    let tooltip = read_tooltip_line_values(state);
    let stripped_text = stripped_text_for_frame(state, id, text.clone())?;
    let (is_tooltip, should_update_button_child, editbox_text_changed) =
        update_text_frame(state, id, &text, &stripped_text)?;
    sync_button_text_child(state, id, &text, &stripped_text, should_update_button_child)?;
    set_text_secret_origin(state, id, secret)?;
    refresh_text_measurements(state, id);
    if is_tooltip {
        sync_tooltip_text(state, id, text, tooltip)?;
    }
    if editbox_text_changed {
        fire_editbox_text_script(state, id, "OnTextSet", &[])?;
    }
    Ok(0)
}

// The first explicit empty write initializes an EditBox even though its
// previous public text also reads empty. Preserve subsequent equal-value no-ops.
fn mark_initial_empty_editbox_write(
    state: &LuaState,
    id: u64,
    text: &Option<String>,
) -> LuaResult<()> {
    if text.as_deref() != Some("") {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    let initial = sim.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == WidgetType::EditBox && frame_text_value(&sim, frame, false).is_none()
    });
    if initial && let Some(frame) = sim.widgets.get_mut(id) {
        frame.mark_editbox_text_changed(Some(false));
    }
    Ok(())
}

fn truncate_editbox_text(
    state: &LuaState,
    id: u64,
    text: Option<String>,
) -> LuaResult<Option<String>> {
    let Some(mut text) = text else {
        return Ok(None);
    };
    let limit = borrow_state(state)?
        .widgets
        .get(id)
        .filter(|frame| frame.widget_type == WidgetType::EditBox && frame.editbox_max_letters > 0)
        .map(|frame| frame.editbox_max_letters as usize);
    if let Some(limit) = limit
        && let Some((boundary, _)) = text.char_indices().nth(limit)
    {
        text.truncate(boundary);
    }
    Ok(Some(text))
}

pub(crate) fn fire_editbox_text_script(
    state: &mut LuaState,
    id: u64,
    handler_name: &str,
    args: &[Val],
) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, id)?;
    for handler in handlers {
        let mut call_args = Vec::with_capacity(args.len() + 1);
        call_args.push(frame);
        call_args.extend_from_slice(args);
        if let Err(error) = protected_lua_pcall_state(state, handler, &call_args) {
            call_error_handler_state(state, &error);
        }
    }
    Ok(())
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
            crate::render::strip_wow_markup(&strip_html_tags(&value))
        } else {
            crate::render::strip_wow_markup(&value)
        }
    })
}

fn leading_wow_text_color(text: &Option<String>) -> Option<Color> {
    let text = text.as_deref()?;
    let color_code = text.strip_prefix("|c")?.get(..8)?;
    let argb = u32::from_str_radix(color_code, 16).ok()?;
    let a = ((argb >> 24) & 0xff) as f32 / 255.0;
    let r = ((argb >> 16) & 0xff) as f32 / 255.0;
    let g = ((argb >> 8) & 0xff) as f32 / 255.0;
    let b = (argb & 0xff) as f32 / 255.0;
    Some(Color::new(r, g, b, a))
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

fn drawn_text(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or_default()
}

fn update_text_frame(
    state: &mut LuaState,
    id: u64,
    text: &Option<String>,
    stripped_text: &Option<String>,
) -> LuaResult<(bool, bool, bool)> {
    let mut sim = borrow_state_mut(state)?;
    let frame = sim.widgets.get(id);
    let current_text = frame.and_then(|frame| frame_text_value(&sim, frame, false));
    let current_stripped_text = frame.and_then(|frame| frame_text_value(&sim, frame, true));
    let is_tooltip = frame
        .map(|frame| frame.widget_type == WidgetType::GameTooltip)
        .unwrap_or(false);
    let is_editbox = frame.is_some_and(|frame| frame.widget_type == WidgetType::EditBox);
    let editbox_text_changed = is_editbox
        && current_text.as_deref().unwrap_or_default() != text.as_deref().unwrap_or_default();
    let editbox_text_storage_changed = is_editbox && current_text != *text;
    let is_button = matches!(
        frame.map(|frame| frame.widget_type),
        Some(WidgetType::Button | WidgetType::CheckButton)
    );
    let inline_color = leading_wow_text_color(text);
    let has_button_text_child = frame.and_then(button_text_child_id).is_some();
    let changed = is_tooltip || current_text != *text || current_stripped_text != *stripped_text;
    // nil and "" draw nothing alike; only a change to what is drawn needs a redraw.
    let drawn_changed = is_tooltip
        || drawn_text(&current_text) != drawn_text(text)
        || drawn_text(&current_stripped_text) != drawn_text(stripped_text)
        || inline_color.is_some_and(|color| frame.is_some_and(|f| f.text_color != color));
    if drawn_changed {
        sim.widgets.mark_visual_dirty(id);
    }
    if changed && let Some(frame) = sim.widgets.get_mut(id) {
        frame.text = text.clone();
        frame.text_stripped = stripped_text.clone();
        frame.text_segments.clear();
        if editbox_text_changed {
            // INFERRED (R88et-b): consumer counter evidence cannot tell deferred delivery from suppression;
            // the simulator defers OnTextChanged so MoneyInputFrame reads its caller-updated counter.
            frame.mark_editbox_text_changed(Some(false));
        }
        if editbox_text_storage_changed {
            let len = text.as_deref().unwrap_or("").chars().count() as i32;
            frame.editbox_cursor_pos = frame.editbox_cursor_pos.clamp(0, len);
            if let Some((start, end)) = &mut frame.editbox_highlight_range {
                *start = (*start).clamp(0, len);
                *end = (*end).clamp(0, len);
            }
        }
        if let Some(color) = inline_color {
            frame.text_color = color;
        }
    }
    let should_update_button_child =
        is_button && (changed || (!has_button_text_child && text.is_some()));
    Ok((is_tooltip, should_update_button_child, editbox_text_changed))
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
        let inline_color = leading_wow_text_color(text);
        if let Some(text_child) = sim.widgets.get_mut_visual(text_child_id) {
            text_child.text = text.clone();
            text_child.text_stripped = stripped_text.clone();
            if let Some(color) = inline_color {
                text_child.text_color = color;
            }
        }
    }
    refresh_text_measurements(state, text_child_id);
    Ok(())
}

fn update_auto_text_height(state: &mut LuaState, id: u64) {
    let Some(current) = read_auto_text_height_state(state, id) else {
        return;
    };
    if current.fits_html {
        let height = simple_html::measure_document_height(state, id);
        apply_auto_text_height(state, id, height);
        return;
    }
    if !should_update_auto_text_height(&current) {
        return;
    }
    let Ok(wrap_width) = text_measurement_wrap_width(state, id) else {
        return;
    };
    let height = measure_text_height(state, id, wrap_width) as f32;
    apply_auto_text_height(state, id, height);
}

fn apply_auto_text_height(state: &mut LuaState, id: u64, height: f32) {
    let Ok(mut sim) = borrow_state_mut(state) else {
        return;
    };
    let Some(frame) = sim.widgets.get(id) else {
        return;
    };
    if (frame.height - height).abs() <= f32::EPSILON && frame.height_is_text_auto {
        return;
    }
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return;
    };
    frame.height = height;
    frame.height_is_text_auto = true;
    sim.widgets.mark_rect_dirty(id);
}

fn read_auto_text_height_state(state: &LuaState, id: u64) -> Option<AutoTextHeightState> {
    let sim = borrow_state(state).ok()?;
    sim.widgets.get(id).map(|frame| AutoTextHeightState {
        fits_html: frame.fits_simple_html_contents(),
        is_fontstring: frame.widget_type == WidgetType::FontString,
        multiline_editbox: frame.widget_type == WidgetType::EditBox && frame.editbox_multi_line,
        has_text: frame.text.as_ref().is_some_and(|text| !text.is_empty()),
        height_is_text_auto: frame.height_is_text_auto,
        height: frame.height,
    })
}

fn should_update_auto_text_height(current: &AutoTextHeightState) -> bool {
    (current.multiline_editbox || (current.is_fontstring && current.has_text))
        && (current.height.abs() <= f32::EPSILON || current.height_is_text_auto)
}

pub(crate) fn refresh_auto_text_height_after_width_change(state: &mut LuaState, id: u64) {
    update_auto_text_height(state, id);
    for dependent in constrained_text_dependents(state, id) {
        update_auto_text_height(state, dependent);
    }
}

// Opposing anchors resolve the width from their targets, not the stored
// intrinsic width. A target resize can therefore change a label's line count.
fn constrained_text_dependents(state: &LuaState, id: u64) -> Vec<u64> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    let Some(dependents) = sim.widgets.get_anchor_dependents(id) else {
        return Vec::new();
    };
    let mut pending: Vec<_> = dependents.iter().copied().collect();
    let mut visited = rustc_hash::FxHashSet::default();
    let mut text = Vec::new();
    while let Some(next) = pending.pop() {
        if next == id || !visited.insert(next) {
            continue;
        }
        if sim.widgets.get(next).is_some_and(|frame| {
            let auto_height = frame.height_is_text_auto || frame.fits_simple_html_contents();
            auto_height && frame.has_pinned_horizontal_span()
        }) {
            text.push(next);
        }
        if let Some(dependents) = sim.widgets.get_anchor_dependents(next) {
            pending.extend(dependents.iter().copied());
        }
    }
    text
}

pub(crate) fn update_auto_text_width(state: &mut LuaState, id: u64) {
    let should_update = {
        let Ok(sim) = borrow_state(state) else {
            return;
        };
        sim.widgets.get(id).is_some_and(|frame| {
            frame.widget_type == WidgetType::FontString
                && (frame.width <= 0.0 || frame.width_is_text_auto)
        })
    };
    if !should_update {
        return;
    }

    let width = measure_text_width(state, id) as f32;
    let Ok(mut sim) = borrow_state_mut(state) else {
        return;
    };
    let Some(frame) = sim.widgets.get_mut(id) else {
        return;
    };
    if frame.width > 0.0 && !frame.width_is_text_auto {
        return;
    }
    let width_changed = (frame.width - width).abs() > 0.5;
    let auto_flag_changed = !frame.width_is_text_auto;
    if !width_changed && !auto_flag_changed {
        return;
    }
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return;
    };
    frame.width = width;
    frame.width_is_text_auto = true;
    sim.widgets.mark_rect_dirty(id);
    drop(sim);
    crate::lua_api::frame::methods::core_state::size::mark_nearest_layout_parent_dirty(state, id);
}

pub(crate) fn refresh_text_measurements(state: &mut LuaState, id: u64) {
    update_auto_text_width(state, id);
    update_auto_text_height(state, id);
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
    let mut sim = borrow_state_mut(state)?;
    crate::lua_api::frame::methods::widgets::release_tooltip_attachments(&mut sim, id);
    let td = sim.tooltips.entry(id).or_default();
    td.lines.clear();
    td.anchored_left_lines = 0;
    td.spell_id = None;
    let Some(text) = text else { return Ok(false) };
    let show = !text.is_empty() && td.owner_id.is_some();
    // WM84 section 3: SetText passes explicit row inset zero.
    let inset = td.extra_inset;
    td.lines.push(tooltip_text_line(text, tooltip, inset));
    Ok(show)
}

fn tooltip_text_line(
    text: String,
    tooltip: TooltipLineValues,
    inset: f32,
) -> crate::lua_api::tooltip::TooltipLine {
    crate::lua_api::tooltip::TooltipLine {
        left_text: text,
        left_color: (
            val_to_f32(tooltip.r, 1.0),
            val_to_f32(tooltip.g, 1.0),
            val_to_f32(tooltip.b, 1.0),
        ),
        left_segments: Vec::new(),
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: matches!(tooltip.wrap, Val::Bool(true)),
        texture: None,
        inset,
    }
}

fn sync_tooltip_text(
    state: &mut LuaState,
    id: u64,
    text: Option<String>,
    tooltip: TooltipLineValues,
) -> LuaResult<()> {
    let has_text = text.is_some();
    mirror_tooltip_text_fields(state, id, text.clone(), tooltip);
    let show = replace_tooltip_lines(state, id, text, tooltip)?;
    if has_text {
        crate::lua_api::frame::methods::widgets::tooltip::sync_tooltip_title(state, id)?;
    }
    if show {
        show_tooltip_from_set_text(state, id)?;
    }
    Ok(())
}

fn show_tooltip_from_set_text(state: &LuaState, id: u64) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let mut sim = borrow_state_mut(state)?;
    // INFERRED: the original Time Left hover has no separate Show call.
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        crate::lua_api::frame::methods::widgets::size_tooltip_on_native_trigger(
            state, &mut sim, id,
        );
    }
    sim.set_frame_visible(id, true);
    Ok(())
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
        Val::Str(s) => state
            .gc
            .string_arena
            .get(s)
            .map(|ls| String::from_utf8_lossy(ls.data()).to_string()),
        Val::Num(n) => Some(n.to_string()),
        _ => None,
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

pub(super) fn clear_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    clear_frame_text(&mut sim, id);
    let text_child_id = sim.widgets.get(id).and_then(button_text_child_id);
    if let Some(child_id) = text_child_id {
        clear_frame_text(&mut sim, child_id);
    }
    Ok(0)
}

fn button_text_child_id(frame: &crate::widget::Frame) -> Option<u64> {
    BUTTON_TEXT_CHILD_KEYS
        .iter()
        .find_map(|key| frame.children_keys.get(*key).copied())
}

fn clear_frame_text(sim: &mut SimState, id: u64) {
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.secret_text = false;
        frame.text = Some(String::new());
        frame.text_stripped = Some(String::new());
        frame.text_segments.clear();
    }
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

fn frame_text_measurement(state: &LuaState, id: u64) -> (String, Option<String>, f32) {
    let sim = borrow_state(state).expect("sim state should exist");
    let Some(frame) = sim.widgets.get(id) else {
        return (String::new(), None, 12.0);
    };
    let measurement_frame = text_measurement_frame(&sim, frame);
    let text = frame_text_value(&sim, measurement_frame, true).unwrap_or_default();
    (
        text,
        measurement_frame.font.clone(),
        measurement_frame.font_size,
    )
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
    let (text, font, font_size) = frame_text_measurement(state, id);
    if let Some(markup) = frame_inline_icon_markup(state, id) {
        // Inline |T/|A icons take their width in the line, scaled with the
        // text like the glyphs around them.
        let text_scale = frame_text_scale_value(state, id);
        let line_height =
            crate::render::font::line_height_for_font_size(font_size, false).unwrap_or(font_size);
        let unscaled = crate::render::inline_markup::first_line_width_fontstring(
            &markup,
            line_height,
            text_scale as f32,
            |piece| {
                (measure_width_in_frame_font(state, id, piece, font.as_deref(), font_size)
                    / text_scale) as f32
            },
        );
        return f64::from(unscaled) * text_scale;
    }
    measure_width_in_frame_font(state, id, &text, font.as_deref(), font_size)
}

/// The measured text with its escapes, when it holds an inline icon.
fn frame_inline_icon_markup(state: &LuaState, id: u64) -> Option<String> {
    let sim = borrow_state(state).expect("sim state should exist");
    let frame = sim.widgets.get(id)?;
    let measurement_frame = text_measurement_frame(&sim, frame);
    frame_text_value(&sim, measurement_frame, false)
        .filter(|text| crate::render::inline_markup::has_inline_icons(text))
}

fn measure_width_in_frame_font(
    state: &LuaState,
    id: u64,
    text: &str,
    font: Option<&str>,
    font_size: f32,
) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let text_scale = frame_text_scale_value(state, id);
    if let Some(app) = state.app_data::<crate::lua_api::env::WowLuaAppData>()
        && let Some(font_system) = app.font_system.as_ref()
    {
        return font_system
            .borrow_mut()
            .measure_text_width(text, font, font_size) as f64
            * text_scale;
    }
    approximate_text_width(text, font_size) as f64 * text_scale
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
    let (_, font, font_size) = frame_text_measurement(state, id);
    let width = measure_width_in_frame_font(state, id, &text, font.as_deref(), font_size);
    state.push(Val::Num(width));
    Ok(1)
}

fn measure_text_height(state: &LuaState, id: u64, wrap_width: Option<f32>) -> f64 {
    let (text, font, font_size) = frame_text_measurement(state, id);
    let text_scale = frame_text_scale_value(state, id);
    let (spacing, smooth_scaling) = borrow_state(state)
        .expect("sim state should exist")
        .widgets
        .get(id)
        .map(|frame| (frame.text_line_spacing, frame.font_string_smooth_scaling))
        .unwrap_or((0.0, false));
    let markup = frame_inline_icon_markup(state, id);
    if text.is_empty() && markup.is_none() {
        return 0.0;
    }
    if let Some(app) = state.app_data::<crate::lua_api::env::WowLuaAppData>()
        && let Some(font_system) = app.font_system.as_ref()
    {
        let mut font_system = font_system.borrow_mut();
        let height = match markup.as_deref() {
            // Inline |T/|A icons: one line at least, lines raised to tall icons.
            Some(markup) => font_system.measure_markup_height(
                markup,
                font.as_deref(),
                font_size,
                wrap_width,
                spacing,
                smooth_scaling,
            ),
            None => font_system.measure_text_height(
                &text,
                font.as_deref(),
                font_size,
                wrap_width,
                spacing,
                smooth_scaling,
            ),
        };
        return height as f64 * text_scale;
    }
    let mut height = approximate_text_height(&text, font_size, wrap_width, spacing, smooth_scaling);
    if let Some(markup) = markup
        && let Some(line_height) =
            crate::render::font::line_height_for_font_size(font_size, smooth_scaling)
    {
        let raised: f32 = crate::render::inline_markup::line_heights(&markup, line_height)
            .iter()
            .map(|line| line - line_height)
            .sum();
        height = height.max(line_height) + raised;
    }
    height as f64 * text_scale
}

/// Return FontString-local width; R88d verifies native cached width is divided by FontString scale.
pub(super) fn get_string_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    state.push(Val::Num(measure_text_width(state, id)));
    Ok(1)
}

/// Return FontString-local height; R88d verifies native cached height is divided by FontString scale.
pub(super) fn get_string_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let wrap_width = text_measurement_wrap_width(state, id)?;
    state.push(Val::Num(measure_text_height(state, id, wrap_width)));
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
    if !frame.word_wrap || !frame.text_width_is_constrained() {
        return None;
    }
    let width = if frame.has_pinned_horizontal_span() {
        let rect = crate::layout::compute_frame_rect(
            &sim.widgets,
            frame.id,
            sim.screen_width,
            sim.screen_height,
        );
        rect.width / frame.effective_scale.max(1e-6)
    } else {
        frame.width
    };
    (width > 0.0).then_some(width)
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
    let height = sim
        .widgets
        .get(id)
        .map(|frame| {
            let line_height = crate::render::font::line_height_for_font_size(
                frame.font_size,
                frame.font_string_smooth_scaling,
            )
            .unwrap_or(0.0);
            line_height as f64 * frame.text_scale.max(0.0)
        })
        .unwrap_or(0.0);
    drop(sim);
    state.push(Val::Num(height));
    Ok(1)
}

pub(super) fn get_num_lines(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(props) = read_line_count_props(state, id)? else {
        state.push(Val::Num(0.0));
        return Ok(1);
    };

    let line_count = if !props.has_text {
        0
    } else {
        let (text, font, font_size) = frame_text_measurement(state, id);
        if let Some(font_system) = state
            .app_data::<crate::lua_api::env::WowLuaAppData>()
            .and_then(|app| app.font_system.as_ref())
        {
            font_system
                .borrow_mut()
                .measure_text_layout(
                    &text,
                    font.as_deref(),
                    font_size,
                    props.wrap_width,
                    0.0,
                    props.smooth_scaling,
                )
                .1
        } else {
            approximate_text_layout(
                &text,
                font_size,
                props.wrap_width,
                0.0,
                props.smooth_scaling,
            )
            .1
        }
    };
    state.push(Val::Num(line_count as f64));
    Ok(1)
}

fn read_line_count_props(state: &LuaState, id: u64) -> LuaResult<Option<LineCountProps>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    Ok(Some(LineCountProps {
        has_text: frame_text_value(&sim, frame, true).is_some_and(|text| !text.is_empty()),
        wrap_width: resolve_text_wrap_width(&sim, frame),
        smooth_scaling: frame.font_string_smooth_scaling,
    }))
}

#[cfg(test)]
mod tests;
