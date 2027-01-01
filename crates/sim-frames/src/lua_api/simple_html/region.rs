use crate::lua_api::globals::create_frame::helpers_shared::register_region;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::widget::{AnchorPoint, Frame, WidgetType};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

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

pub fn stored_region(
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

pub fn create_region(
    state: &mut LuaState,
    frame: u64,
    owner: LineOwner,
    index: usize,
) -> LuaResult<u64> {
    let mut region = Frame::new(WidgetType::FontString, None, Some(frame));
    if let Some(parent) = borrow_state(state)?.widgets.get(frame) {
        region.full_lockdown = parent.full_lockdown;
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
pub fn place_region(state: &mut LuaState, id: u64, frame: u64, place: BlockPlace) -> LuaResult<()> {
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
