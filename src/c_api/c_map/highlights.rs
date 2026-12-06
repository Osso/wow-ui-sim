//! Host-selected map highlight geometry and artwork (R88h140).

use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::ops::RangeInclusive;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod admin;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) use admin::register_admin;

#[derive(Clone, Debug)]
pub(crate) struct Region {
    x: RangeInclusive<f64>,
    y: RangeInclusive<f64>,
    file_id: u32,
    atlas: Option<String>,
    placement: [f64; 6],
}

#[derive(Clone, Debug)]
pub(crate) struct Pulse {
    file_id: u32,
    atlas: Option<String>,
    placement: [f64; 6],
}

// MapDocumentation.lua:264–286 (Retail/Forever); :213 (classic prior surface).
pub(super) fn register(state: &mut LuaState, table: super::LuaTableRef) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::Wrath) {
        return Ok(());
    }
    table_set_rust_fn_static(state, table, "GetMapHighlightInfoAtPosition", query)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(state, table, "GetMapHighlightPulseInfo", pulse)?;
    }
    Ok(())
}

fn pulse(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let pulse = borrow_state(state)?.map_highlight_pulses.get(&id).cloned();
    let Some(pulse) = pulse else {
        return Ok(0);
    };
    let atlas = pulse
        .atlas
        .as_ref()
        .map_or(Val::Nil, |name| create_string(state, name));
    state.push(Val::Num(f64::from(pulse.file_id)));
    state.push(atlas);
    for component in pulse.placement {
        state.push(Val::Num(component));
    }
    Ok(8)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let Some(region) = query_region(state)? else {
        return Ok(0);
    };
    let atlas = region
        .atlas
        .as_ref()
        .map_or(Val::Nil, |name| create_string(state, name));
    state.push(Val::Num(f64::from(region.file_id)));
    state.push(atlas);
    for component in region.placement {
        state.push(Val::Num(component));
    }
    Ok(8)
}

fn query_region(state: &LuaState) -> LuaResult<Option<Region>> {
    let sim = borrow_state(state)?;
    if sim.map_highlights.is_empty() {
        return Ok(None);
    }
    let id = i32::from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    let Some(regions) = sim.map_highlights.get(&id) else {
        return Ok(None);
    };
    Ok(nearest_region(regions, x, y).cloned())
}

fn nearest_region(regions: &[Region], x: f64, y: f64) -> Option<&Region> {
    // R88h140: inclusive rectangles with a squared center-distance comparison.
    // INFERRED: a tie keeps the first supplied candidate; native order is unknown.
    regions
        .iter()
        .filter(|region| region.x.contains(&x) && region.y.contains(&y))
        .map(|region| (distance_to_center(region, x, y), region))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, region)| region)
}

fn distance_to_center(region: &Region, x: f64, y: f64) -> f64 {
    let dx = x - f64::midpoint(*region.x.start(), *region.x.end());
    let dy = y - f64::midpoint(*region.y.start(), *region.y.end());
    dx * dx + dy * dy
}
