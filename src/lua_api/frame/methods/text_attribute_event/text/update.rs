use super::{
    button_text_child_id, frame_text_value, leading_wow_text_color, prepare_stripped_text,
};
use crate::lua_api::methods::borrow_state_mut;
use crate::widget::{Frame, WidgetType};
use rilua::{LuaResult, vm::state::LuaState};

fn drawn_text(text: &Option<String>) -> &str {
    text.as_deref().unwrap_or_default()
}

fn update_editbox(frame: &mut Frame, visible_change: bool) {
    if visible_change {
        // INFERRED (R88et-b): defer OnTextChanged so MoneyInputFrame reads its updated counter.
        frame.mark_editbox_text_changed(Some(false));
    }
    let len = drawn_text(&frame.text).chars().count() as i32;
    frame.editbox_cursor_pos = frame.editbox_cursor_pos.clamp(0, len);
    if let Some((start, end)) = &mut frame.editbox_highlight_range {
        *start = (*start).clamp(0, len);
        *end = (*end).clamp(0, len);
    }
}

fn should_sync_button(frame: Option<&Frame>, changed: bool, has_text: bool) -> bool {
    frame.is_some_and(|frame| {
        matches!(
            frame.widget_type,
            WidgetType::Button | WidgetType::CheckButton
        ) && (changed || (has_text && button_text_child_id(frame).is_none()))
    })
}

fn store_text(
    frame: &mut Frame,
    text: &Option<String>,
    stripped: &Option<String>,
    color: Option<crate::widget::Color>,
) {
    frame.text = text.clone();
    frame.text_stripped = stripped.clone();
    frame.text_segments.clear();
    if let Some(color) = color {
        frame.text_color = color;
    }
}

pub(super) fn store_fontstring_text(
    state: &LuaState,
    id: u64,
    text: &Option<String>,
    secret: bool,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(false);
    };
    frame.secret_text = secret;
    if frame.text == *text {
        return Ok(false);
    }
    // GetText distinguishes nil from ""; item 45's geometry gate does not.
    let next_text = drawn_text(text);
    let visible_change = drawn_text(&frame.text) != next_text;
    let stripped = prepare_stripped_text(WidgetType::FontString, text.clone());
    store_text(frame, text, &stripped, leading_wow_text_color(text));
    if !visible_change {
        return Ok(false);
    }
    if next_text.is_empty() && frame.height_is_text_auto {
        frame.height = 0.0;
    }
    sim.widgets.invalidate_rect_chain(id);
    sim.widgets.mark_rect_dirty(id);
    Ok(true)
}

pub(super) fn update_text_frame(
    state: &mut LuaState,
    id: u64,
    text: &Option<String>,
    stripped: &Option<String>,
) -> LuaResult<(bool, bool, bool)> {
    let mut sim = borrow_state_mut(state)?;
    let frame = sim.widgets.get(id);
    let current = frame.and_then(|f| frame_text_value(&sim, f, false));
    let plain = frame.and_then(|f| frame_text_value(&sim, f, true));
    let tooltip = frame.is_some_and(|f| f.widget_type == WidgetType::GameTooltip);
    let editbox = frame.is_some_and(|f| f.widget_type == WidgetType::EditBox);
    let changed = tooltip || current != *text || plain != *stripped;
    let button = should_sync_button(frame, changed, text.is_some());
    let color = leading_wow_text_color(text);
    // nil and "" have different storage but draw the same text.
    let visible_change = drawn_text(&current) != drawn_text(text);
    let recolor = color.is_some_and(|c| frame.is_some_and(|f| f.text_color != c));
    if tooltip || visible_change || drawn_text(&plain) != drawn_text(stripped) || recolor {
        sim.widgets.mark_visual_dirty(id);
    }
    if changed && let Some(frame) = sim.widgets.get_mut(id) {
        store_text(frame, text, stripped, color);
        if editbox && current != *text {
            update_editbox(frame, visible_change);
        }
    }
    Ok((tooltip, button, editbox && visible_change))
}
