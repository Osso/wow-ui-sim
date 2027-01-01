pub(crate) use sim_base::lua_api::frame::methods::text_attribute_event::text::refresh_text_after_display_change;
pub(crate) use sim_frames::lua_api::frame::methods::text_attribute_event::text::set_frame_text_value;
pub(crate) use sim_frames::lua_api::frame::methods::text_attribute_event::text::set_text_byte_limit;
mod style;
pub(crate) use style::set_smooth_scaling;

#[cfg(test)]
mod tests;
