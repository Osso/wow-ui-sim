//! Pure helper modules plus the rilua-backed frame method registrars.

pub(crate) use sim_frames::lua_api::frame::methods::special_texture_method;
pub(crate) mod button_anchor_hierarchy;
pub(crate) mod core_state;
pub(crate) mod forbidden_aspects;
pub(crate) mod map_frames;
pub(crate) mod methods_hierarchy;
pub(crate) mod misc;
pub(crate) mod text_attribute_event;
pub(crate) mod widget_scroll;
pub(crate) mod widgets;

pub(crate) use widgets::texture::set_wrap_modes_for_xml;
