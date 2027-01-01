//! `C_Map.GetWorldPosFromMapPos` and `C_Map.GetMapPosFromWorldPos`: conversion through the
//! `UiMapAssignment` rows of the client.
//!
//! VERIFIED for Mists and Retail by static analysis (clean-room answer 153); INFERRED for
//! the other clients. World X falls with UI y, world Y with UI x.
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use super::assignment_choice::{Point, choose, single, world_map_rows};
use super::assignments::{Assignment, map_system, rows_of};
use super::create_world_position_vector;
use super::map_conversion::position_on_map;
use super::map_rects::map_link;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, table_get};
use crate::lua_bridge::{FromStack, stack_val};

const WORLD_POS_USAGE: &str =
    "Usage: local continentID, worldPosition = C_Map.GetWorldPosFromMapPos(uiMapID, mapPosition)";
const MAP_POS_USAGE: &str = "Usage: local uiMapID, mapPosition = C_Map.GetMapPosFromWorldPos(continentID, worldPosition [, overrideUiMapID])";

/// `UiMap.Flags` bit of a map that cannot be the override.
const NO_OVERRIDE_FLAG: i32 = 0x80;

pub(super) fn get_world_pos_from_map_pos(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map = read_id(state, 1, WORLD_POS_USAGE)?;
    let point = read_position(state, 2, WORLD_POS_USAGE)?;
    let is_known = map_link(&*borrow_state(state)?, ui_map).is_some();
    let result = is_known.then(|| on_world_map(ui_map, point)).flatten();
    push_result(state, result)
}

pub(super) fn get_map_pos_from_world_pos(state: &mut LuaState) -> LuaResult<u32> {
    let continent = read_id(state, 1, MAP_POS_USAGE)?;
    let world = read_position(state, 2, MAP_POS_USAGE)?;
    let override_map = match stack_val(state, 3) {
        Val::Nil => 0,
        _ => read_id(state, 3, MAP_POS_USAGE)?,
    };
    let result = {
        let sim = borrow_state(state)?;
        if override_map == 0 {
            assigned_position(&sim, continent, world, 0)
        } else {
            position_on_override(&sim, continent, world, override_map)
        }
    };
    push_result(state, result)
}

/// A number in the signed 32-bit range, without its fraction.
fn read_id(state: &LuaState, index: i32, usage: &'static str) -> LuaResult<i32> {
    let value = f64::from_stack(state, index).map_err(|_| runtime_error(usage))?;
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) {
        return Err(runtime_error(usage));
    }
    Ok(value as i32)
}

fn read_position(state: &mut LuaState, index: i32, usage: &'static str) -> LuaResult<Point> {
    let position = stack_val(state, index);
    if !matches!(position, Val::Table(_)) {
        return Err(runtime_error(usage));
    }
    let (Val::Num(x), Val::Num(y)) = (
        table_get(state, position, "x"),
        table_get(state, position, "y"),
    ) else {
        return Err(runtime_error(usage));
    };
    Ok(single((x, y)))
}

/// A conversion without a result returns no values (INFERRED).
fn push_result(state: &mut LuaState, result: Option<(i32, Point)>) -> LuaResult<u32> {
    let Some((id, (x, y))) = result else {
        return Ok(0);
    };
    let position = create_world_position_vector(state, f64::from(x), f64::from(y))?;
    state.push(Val::Num(f64::from(id)));
    state.push(position);
    Ok(2)
}

/// The usable row of a map for a UI position: rows that contain it go first, then the
/// nearest center. The first row wins a tie.
pub(super) fn row_at(ui_map: i32, point: Point) -> Option<&'static Assignment> {
    rows_of(ui_map)
        .filter(|row| has_ui_area(row) && world_map(row).is_some())
        .min_by(|a, b| {
            let is_outside = |row: &Assignment| !contains(row, point);
            let distance = |row: &Assignment| ui_center_distance(row, point);
            is_outside(a)
                .cmp(&is_outside(b))
                .then_with(|| distance(a).total_cmp(&distance(b)))
        })
}

/// The world map and the world position of a position on a UI map.
pub(super) fn on_world_map(ui_map: i32, point: Point) -> Option<(i32, Point)> {
    let row = row_at(ui_map, point)?;
    Some((world_map(row)?, world_position(row, point)))
}

fn has_ui_area(row: &Assignment) -> bool {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    max.0 - min.0 >= f32::EPSILON && max.1 - min.1 >= f32::EPSILON
}

/// Whether the UI rectangle of the row contains the UI position, edges included.
pub(super) fn contains(row: &Assignment, (x, y): Point) -> bool {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    (min.0..=max.0).contains(&x) && (min.1..=max.1).contains(&y)
}

fn ui_center_distance(row: &Assignment, (x, y): Point) -> f32 {
    let (min, max) = (single(row.ui_min), single(row.ui_max));
    let dx = (min.0 + max.0) / 2.0 - x;
    let dy = (min.1 + max.1) / 2.0 - y;
    dx * dx + dy * dy
}

/// The world map of a row; a row with a negative `MapID` has the one of its area.
fn world_map(row: &Assignment) -> Option<i32> {
    if row.continent >= 0 {
        return Some(row.continent);
    }
    area_world_map(row.area)
}

#[cfg(feature = "retail-12-1-5")]
fn area_world_map(area: i32) -> Option<i32> {
    let area = u32::try_from(area).ok()?;
    sim_data_profile::area_table_retail::get_continent_id(area).map(i32::from)
}

/// The exports of these clients have no row with a negative `MapID`. The Retail rows that
/// Wrath reads have some, for maps that Wrath does not have.
#[cfg(not(feature = "retail-12-1-5"))]
fn area_world_map(_area: i32) -> Option<i32> {
    None
}

/// A position outside the UI rectangle of the row is extrapolated.
pub(super) fn world_position(row: &Assignment, (x, y): Point) -> Point {
    let (ui_min, ui_max) = (single(row.ui_min), single(row.ui_max));
    let (region_min, region_max) = (single(row.region_min), single(row.region_max));
    let tx = (x - ui_min.0) / (ui_max.0 - ui_min.0);
    let ty = (y - ui_min.1) / (ui_max.1 - ui_min.1);
    (
        blend(region_max.0, region_min.0, ty),
        blend(region_max.1, region_min.1, tx),
    )
}

/// A position outside the world region of the row is extrapolated.
pub(super) fn map_position(row: &Assignment, (x, y): Point) -> Point {
    let (ui_min, ui_max) = (single(row.ui_min), single(row.ui_max));
    let (region_min, region_max) = (single(row.region_min), single(row.region_max));
    let tx = region_fraction(x, region_min.0, region_max.0);
    let ty = region_fraction(y, region_min.1, region_max.1);
    (blend(ui_max.0, ui_min.0, ty), blend(ui_max.1, ui_min.1, tx))
}

/// The middle for a region without a span.
fn region_fraction(value: f32, low: f32, high: f32) -> f32 {
    let span = high - low;
    if span <= f32::EPSILON {
        0.5
    } else {
        (value - low) / span
    }
}

pub(super) fn blend(start: f32, end: f32, fraction: f32) -> f32 {
    (1.0 - fraction) * start + fraction * end
}

/// The map chosen for a world position and the position on it. The region of the winner
/// does not have to contain the position, and no parent map replaces the winner.
///
/// Rows of related world maps have no data here.
fn assigned_position(
    sim: &SimState,
    continent: i32,
    world: Point,
    system: i32,
) -> Option<(i32, Point)> {
    let winner = choose(world_map_rows(sim, continent, system), world)?;
    Some((winner.ui_map, map_position(winner, world)))
}

/// The taxi map of a world position and the position on it, y from the top.
#[cfg(classic_client_api)]
pub(crate) fn taxi_map_position(
    sim: &SimState,
    continent: i32,
    world: Point,
) -> Option<(i32, Point)> {
    const TAXI_SYSTEM: i32 = 1;
    assigned_position(sim, continent, world, TAXI_SYSTEM)
}

/// The override selects the map system and the map of the returned position. The winner
/// is converted; it is not projected again on the override. A row of the override must
/// also accept the world map.
fn position_on_override(
    sim: &SimState,
    continent: i32,
    world: Point,
    override_map: i32,
) -> Option<(i32, Point)> {
    if map_link(sim, override_map)?.flags & NO_OVERRIDE_FLAG != 0 {
        return None;
    }
    let (winner, point) = assigned_position(sim, continent, world, map_system(override_map))?;
    let converted = position_on_map(sim, winner, override_map, point)?;
    let has_world_map = |row: &Assignment| row.continent == continent || row.continent < 0;
    rows_of(override_map)
        .any(has_world_map)
        .then_some((override_map, converted))
}

#[cfg(test)]
#[path = "world_position_tests.rs"]
mod tests;
