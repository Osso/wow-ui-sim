pub use sim_frames::lua_api::frame::methods::text_attribute_event::register_all;
mod events;
pub(crate) use events::accept_xml_script;
pub(crate) mod script_input;
mod text;
pub(crate) use text::refresh_text_after_display_change;
pub(crate) use text::set_frame_text_value;
pub(crate) use text::set_smooth_scaling;
pub(crate) use text::set_text_byte_limit;
