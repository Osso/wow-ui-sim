//! The FontString of a SimpleHTML text block, which is the `region` argument of
//! the hyperlink scripts.

use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::create_frame::helpers_shared::register_region;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::widget::{AnchorPoint, Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Vertical place of a text block, in the UI units of its SimpleHTML frame.
#[derive(Clone, Copy, PartialEq)]
pub struct BlockPlace {
    pub index: usize,
    /// Distance from the top of the frame down to the top of the block.
    pub top: f32,
    pub height: f32,
}

/// The FontString of the text block at `place` of SimpleHTML `frame`. It is
/// created on first use, one for each block, and placed over the block. It has
/// no text, because the frame draws the text.
pub fn block_region(env: &WowLuaEnv, frame: u64, place: BlockPlace) -> LuaResult<Val> {
    env.loader_env().with_state(|state| {
        let id = match stored_region(state, frame, place.index)? {
            Some(id) => id,
            None => create_region(state, frame, place.index)?,
        };
        place_region(state, id, frame, place)?;
        frame_ref(state, id)
    })
}

fn stored_region(state: &LuaState, frame: u64, block: usize) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    let data = sim.widgets.get(frame).and_then(|f| f.simple_html.as_ref());
    Ok(data.and_then(|data| data.block_regions.get(&block).copied()))
}

fn create_region(state: &mut LuaState, frame: u64, block: usize) -> LuaResult<u64> {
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
    if let Some(parent) = sim.widgets.get_mut(frame) {
        let data = parent.simple_html.get_or_insert_with(Default::default);
        data.block_regions.insert(block, id);
    }
    Ok(id)
}

/// The region has the width of the frame, so a link offset from its left edge
/// is the offset in the document.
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
