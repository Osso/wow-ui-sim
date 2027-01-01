//! Texture / draw-layer widget methods.

pub(super) use sim_frames::lua_api::frame::methods::widgets::texture::register_texture;
mod atlas;
pub(crate) use atlas::{set_wrap_modes_for_xml, texture_file_size};
