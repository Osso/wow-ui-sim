//! The FontString of a text line that a frame draws itself, which is the
//! `region` argument of the hyperlink scripts: a SimpleHTML text block or a
//! line of a native MessageFrame.

use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::create_frame::helpers_shared::register_region;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::widget::{AnchorPoint, Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Vertical place of a text line, in the UI units of the frame that draws it.
#[derive(Clone, Copy, PartialEq)]
pub struct BlockPlace {
    pub index: usize,
    /// Distance from the top of the frame down to the top of the line.
    pub top: f32,
    pub height: f32,
}

/// Which frame draws the text of the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineOwner {
    /// `index` counts the text blocks of a SimpleHTML frame.
    HtmlBlock,
    /// `index` counts the shown lines of a MessageFrame from the newest.
    MessageLine,
}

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

fn stored_region(
    state: &LuaState,
    frame: u64,
    owner: LineOwner,
    index: usize,
) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    let stored = match owner {
        LineOwner::HtmlBlock => (sim.widgets.get(frame))
            .and_then(|f| f.simple_html.as_ref())
            .and_then(|data| data.block_regions.get(&index)),
        LineOwner::MessageLine => {
            (sim.message_frames.get(&frame)).and_then(|data| data.line_regions.get(&index))
        }
    };
    Ok(stored.copied())
}

fn create_region(
    state: &mut LuaState,
    frame: u64,
    owner: LineOwner,
    index: usize,
) -> LuaResult<u64> {
    let mut region = Frame::new(WidgetType::FontString, None, Some(frame));
    if let Some(parent) = borrow_state(state)?.widgets.get(frame) {
        region.full_lockdown = parent.full_lockdown;
        region.forbidden = parent.forbidden;
    }
    let id = region.id;
    register_region(state, region)?;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.add_child(frame, id);
    sim.invalidate_strata_buckets();
    match owner {
        LineOwner::HtmlBlock => {
            if let Some(parent) = sim.widgets.get_mut(frame) {
                let data = parent.simple_html.get_or_insert_with(Default::default);
                data.block_regions.insert(index, id);
            }
        }
        LineOwner::MessageLine => {
            let data = sim.message_frames.entry(frame).or_default();
            data.line_regions.insert(index, id);
        }
    }
    Ok(id)
}

/// The region has the width of the frame, so a link offset from its left edge
/// is the offset in the line.
fn place_region(state: &mut LuaState, id: u64, frame: u64, place: BlockPlace) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(region) = sim.widgets.get_mut(id) {
        for point in [AnchorPoint::TopLeft, AnchorPoint::TopRight] {
            region.set_point(point, Some(frame as usize), point, 0.0, -place.top);
        }
        region.height = place.height;
        region.height_is_text_auto = false;
    }
    sim.invalidate_layout_with_dependents(id);
    Ok(())
}
