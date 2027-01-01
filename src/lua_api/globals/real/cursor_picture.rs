//! What the pointer looks like: the only source of its names, files and sizes (clean-room answer 626).
//!
//! The window gives the picture to the system pointer; a screenshot draws it into the scene.
#[cfg(test)]
use crate::client_profile::ACTIVE;
#[cfg(test)]
use crate::client_profile::ClientProfile;
#[cfg(test)]
use crate::lua_api::state::CursorInfo;
pub use sim_frames::lua_api::globals::real::cursor_picture::CursorPicture;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::LARGE_MASK;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::SIZES;
pub use sim_frames::lua_api::globals::real::cursor_picture::cursor_picture;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::icon_path;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::named_picture;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::picture_name;
#[cfg(test)]
pub(super) use sim_frames::lua_api::globals::real::cursor_picture::selector_by_name;
#[cfg(test)]
use sim_frames::lua_api::globals::real::cursor_picture::size_index;

#[cfg(test)]
#[path = "cursor_picture_tests.rs"]
mod tests;
