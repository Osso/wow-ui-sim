//! rilua RustFn equivalents of widget-specific frame methods.
//!
//! Covers: Texture/DrawLayer, Cooldown, EditBox, Slider/CheckButton/StatusBar
//! shared value, StatusBar, ScrollFrame, Model/ModelScene, and GameTooltip
//! widget methods.
//!
//! Each method is a plain `fn(&mut LuaState) -> LuaResult<u32>` (i.e. a
//! `RustFn`) that uses the helpers in `methods` to extract the frame
//! ID from the first stack argument and borrow `SimState`.

pub mod browser;
pub mod checkout;
pub mod cooldown;
pub mod editbox;
pub(crate) use editbox::{
    auto_focus_shown_editbox, ensure_lua_text_allowed, release_invisible_focus,
};
pub mod message_frame;
pub mod model;
pub mod movie;
pub mod shared;
pub mod slider;
pub(crate) use slider::store_slider_step;
pub(crate) use slider::tick_editor_scroll_range;
pub mod statusbar;
pub mod statusbar_fill;
pub mod texture;
pub mod tooltip;
pub(crate) use tooltip::anchor_tooltip_lines;
pub(crate) use tooltip::clear_tooltip_for_hide;
pub(crate) use tooltip::find_health_bar;
pub(crate) use tooltip::hide_health_bar;
pub(crate) use tooltip::release_tooltip_attachments;
pub(crate) use tooltip::size_tooltip_on_native_trigger;
pub(crate) use tooltip::size_wrath_tooltip_on_show;

use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The function behind a special-texture method of a StatusBar, Slider or ColorSelect.
pub(super) fn special_texture_methods()
-> impl Iterator<Item = &'static (&'static str, rilua::vm::closure::RustFn)> {
    statusbar::STATUSBAR_METHODS
        .iter()
        .chain(slider::THUMB_TEXTURE_METHODS)
        .chain(slider::COLORSELECT_TEXTURE_METHODS)
}

pub(crate) fn refresh_scroll_frames_for_resized_frame(
    state: &mut LuaState,
    resized_id: u64,
) -> LuaResult<()> {
    slider::refresh_scroll_frames_for_resized_frame(state, resized_id)
}

pub(crate) fn toggle_checkbutton_for_click(state: &mut LuaState, id: u64) -> LuaResult<()> {
    slider::toggle_checkbutton_for_click(state, id)
}

pub(crate) fn set_statusbar_rotation(sim: &mut crate::lua_api::SimState, id: u64, rotates: bool) {
    statusbar::set_statusbar_rotation(sim, id, rotates);
}

pub(crate) fn set_statusbar_fill_style(sim: &mut crate::lua_api::SimState, id: u64, style: u8) {
    statusbar::set_statusbar_fill_style(sim, id, style);
}

/// Dispatch the shared Clear name without overwriting either widget's handler.
pub fn clear(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let widget_type = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.widget_type);
    match widget_type {
        Some(WidgetType::Cooldown) => cooldown::clear(state),
        Some(WidgetType::MessageFrame) => message_frame::clear(state),
        _ => Err(rilua::runtime_error(
            "Clear is unsupported for this widget type",
        )),
    }
}

/// Dispatch the shared SetUnit name: model widgets bind a unit, tooltips show one.
pub fn set_unit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let widget_type = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.widget_type);
    match widget_type {
        Some(WidgetType::Model | WidgetType::ModelScene | WidgetType::PlayerModel) => {
            model::set_model_unit(state)
        }
        _ => tooltip::set_tooltip_unit(state),
    }
}
