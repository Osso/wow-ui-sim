//! The FontString of a text line that a frame draws itself, which is the
//! `region` argument of the hyperlink scripts: a SimpleHTML text block or a
//! line of a native MessageFrame.

use crate::lua_api::WowLuaEnv;
use crate::lua_api::methods::frame_ref;
use rilua::{LuaResult, Val};
pub use sim_frames::lua_api::simple_html::region::BlockPlace;
pub use sim_frames::lua_api::simple_html::region::LineOwner;
use sim_frames::lua_api::simple_html::region::create_region;
use sim_frames::lua_api::simple_html::region::place_region;
use sim_frames::lua_api::simple_html::region::stored_region;

/// The FontString of the line at `place` of `frame`. It is created on first
/// use, one for each index, and placed over the line. It has no text, because
/// the frame draws the text.
pub fn line_region(
    env: &WowLuaEnv,
    frame: u64,
    owner: LineOwner,
    place: BlockPlace,
) -> LuaResult<Val> {
    env.loader_env().with_state(|state| {
        let id = match stored_region(state, frame, owner, place.index)? {
            Some(id) => id,
            None => create_region(state, frame, owner, place.index)?,
        };
        place_region(state, id, frame, place)?;
        frame_ref(state, id)
    })
}

/// The `region` argument for a link in the FontString `id`.
pub fn font_string_region(env: &WowLuaEnv, id: u64) -> LuaResult<Val> {
    env.loader_env().with_state(|state| frame_ref(state, id))
}
