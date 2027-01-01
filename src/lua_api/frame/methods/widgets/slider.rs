pub(super) use sim_frames::lua_api::frame::methods::widgets::slider::register_scrollframe;
pub(super) use sim_frames::lua_api::frame::methods::widgets::slider::register_shared_value;
pub(super) use sim_frames::lua_api::frame::methods::widgets::slider::register_slider;
pub use sim_frames::lua_api::frame::methods::widgets::slider::set_slider_value_from_drag;
pub(crate) use sim_frames::lua_api::frame::methods::widgets::slider::tick_scroll_range_updates;
mod checkbutton;
mod colorselect;
pub(super) use checkbutton::register_checkbutton;
pub(super) use colorselect::register_colorselect;
