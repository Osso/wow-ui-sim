//! rilua RustFn equivalents of widget-specific frame methods.
//!
//! Covers: Texture/DrawLayer, Cooldown, EditBox, Slider/CheckButton/StatusBar
//! shared value, StatusBar, ScrollFrame, Model/ModelScene, and GameTooltip
//! widget methods.
//!
//! Each method is a plain `fn(&mut LuaState) -> LuaResult<u32>` (i.e. a
//! `RustFn`) that uses the helpers in `methods` to extract the frame
//! ID from the first stack argument and borrow `SimState`.

use sim_frames::lua_api::frame::methods::widgets::clear;
use sim_frames::lua_api::frame::methods::widgets::set_unit;
mod browser;
mod checkout;
mod cooldown;
pub(crate) use cooldown::tick_cooldowns;
#[cfg(community_api)]
pub(crate) use cooldown::tick_countdown_formatters;
mod editbox;
pub mod message_frame;
mod model;
mod movie;
pub(super) mod shared;
mod slider;
pub use slider::set_slider_value_from_drag;
pub(crate) use slider::tick_scroll_range_updates;
mod statusbar;
mod statusbar_fill;
pub(crate) use statusbar_fill::tick_statusbar_fills;
pub(super) mod texture;
pub(crate) use sim_frames::lua_api::frame::methods::widgets::texture::tick_drawn_tiles;
pub(crate) use texture::texture_file_size;
pub(crate) mod tooltip;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(crate) use tooltip::find_health_bar;
pub(crate) use tooltip::update_health_bars;

/// Register all widget-specific methods on the frame metatable.
///
/// Call this after the standard frame metatable has been created,
/// passing its `GcRef<Table>` as `metatable`.
pub fn register_all(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    browser::register_browser(state, metatable)?;
    texture::register_texture(state, metatable)?;
    cooldown::register_cooldown(state, metatable)?;
    checkout::register_checkout(state, metatable)?;
    editbox::register_editbox(state, metatable)?;
    slider::register_slider(state, metatable)?;
    slider::register_shared_value(state, metatable)?;
    slider::register_checkbutton(state, metatable)?;
    slider::register_colorselect(state, metatable)?;
    slider::register_scrollframe(state, metatable)?;
    statusbar::register_statusbar(state, metatable)?;
    model::register_model(state, metatable)?;
    movie::register_movie(state, metatable)?;
    tooltip::register_tooltip(state, metatable)?;
    message_frame::register_message_frame(state, metatable)?;
    table_set_rust_fn_static(state, metatable, "SetUnit", set_unit)?;
    table_set_rust_fn_static(state, metatable, "Clear", clear)
}
