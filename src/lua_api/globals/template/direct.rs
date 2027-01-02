pub use sim_frames::lua_api::globals::template::direct::apply_xml_alpha;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_clips_children;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_id;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_motion_scripts_while_disabled;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_orientation;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_points;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_propagate_mouse_input;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_propagation_flags;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_protected;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_register_for_clicks;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_roleset;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_scale;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_size;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_statusbar_fill;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_text_insets;
pub use sim_frames::lua_api::globals::template::direct::apply_xml_widget_values;
mod editbox;
mod frame_level;

pub use editbox::apply_xml_editbox_attributes;
mod message_frame;
mod node_flags;
mod xml_region_anchor;

pub use message_frame::apply_xml_message_frame_attributes;
pub(crate) use node_flags::apply_node_flags;

pub(crate) use xml_region_anchor::{relative_frame_for_xml, relative_key_for_xml};

pub use frame_level::{apply_template_node_level, apply_xml_frame_level, apply_xml_frame_strata};
