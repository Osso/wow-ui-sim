//! The unit pins of `UnitPositionFrame`s, as the client draws them on a map.

use super::unit_position_on_map;
use crate::lua_api::SimState;
use sim_base::lua_api::frame_substates::{UnitPositionFrameState, UnitPositionUnit};
use std::collections::HashMap;

/// One pin. The position is a fraction of the frame from its top left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitPin {
    /// An atlas name or a texture path.
    pub asset: String,
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub color: [f32; 4],
    /// Counterclockwise angle in radians; 0 is north.
    pub facing: f32,
}

/// The pins of all finalized frames by frame ID, in draw order. A unit without a position on
/// the map of its frame has no pin.
pub fn unit_pins(sim: &SimState) -> HashMap<u64, Vec<UnitPin>> {
    sim.unit_position_frames
        .iter()
        .filter(|(_, frame)| frame.is_finalized)
        .map(|(&id, frame)| (id, frame_pins(sim, frame)))
        .collect()
}

fn frame_pins(sim: &SimState, frame: &UnitPositionFrameState) -> Vec<UnitPin> {
    let Some(map) = frame.ui_map_id else {
        return Vec::new();
    };
    let mut units: Vec<_> = frame.units.iter().collect();
    units.sort_by_key(|unit| unit.sublevel.unwrap_or_default());
    units
        .into_iter()
        .filter_map(|unit| unit_pin(sim, map, unit))
        .collect()
}

fn unit_pin(sim: &SimState, map: i32, unit: &UnitPositionUnit) -> Option<UnitPin> {
    let (x, y) = unit_position_on_map(sim, map, &unit.unit)?;
    let (r, g, b, a) = unit.color.unwrap_or((1.0, 1.0, 1.0, 1.0));
    let facing = sim.player.facing.filter(|_| unit.show_facing == Some(true));
    Some(UnitPin {
        asset: unit.asset.clone()?,
        position: (x as f32, y as f32),
        size: (unit.width? as f32, unit.height? as f32),
        color: [r as f32, g as f32, b as f32, a as f32],
        facing: facing.unwrap_or_default() as f32,
    })
}
