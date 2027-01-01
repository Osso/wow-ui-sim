//! Wrath world map: the shown map, zoom, zone clicks and the player's position.
//!
//! Consumers: Wrath `WorldMapFrame.lua`, `WatchFrame.lua`.
//! `C_Map` on Wrath holds Retail seed data only, so the zone list is in `zones`.
//! Geometry comes from the Retail `UiMapAssignment` rows (INFERRED equal for these zones).
//! The shown map is `wrath_legacy.selected_map`: continent -1 is the cosmic map,
//! 0 the world map, and zone 0 a continent map.

pub(super) mod floors;
pub(super) mod overlays;
pub(super) mod quests;
mod zones;

use super::super::flag;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::ui_map_assignments::{UiMapAssignment, get_ui_map_assignments};
use std::collections::HashMap;
use zones::{CONTINENTS, Continent, Zone};

const COSMIC: (i32, i32) = (-1, 0);
const WORLD: (i32, i32) = (0, 0);
const WORLD_UI_MAP: u32 = 947;
const OUTLAND_WORLD_MAP: i32 = 530;

type Point = (f64, f64);

struct Rect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn contains(&self, (x, y): Point) -> bool {
        (self.left..=self.left + self.width).contains(&x)
            && (self.top..=self.top + self.height).contains(&y)
    }

    /// 0 at the center, 0.5 on an edge.
    fn off_center(&self, (x, y): Point) -> f64 {
        let across = ((x - self.left) / self.width - 0.5).abs();
        let down = ((y - self.top) / self.height - 0.5).abs();
        across.max(down)
    }
}

/// A map that a click on the shown map can open.
struct Target {
    selected: (i32, i32),
    map: &'static Zone,
    rect: Rect,
}

fn continent(number: i32) -> Option<&'static Continent> {
    let index = usize::try_from(number - 1).ok()?;
    CONTINENTS.get(index)
}

fn shown_zone((number, index): (i32, i32)) -> Option<&'static Zone> {
    let zones = continent(number)?.zones;
    zones.get(usize::try_from(index - 1).ok()?)
}

/// The continent or zone map that is shown. The world and cosmic maps are neither.
fn shown_map(selected: (i32, i32)) -> Option<&'static Zone> {
    shown_zone(selected).or_else(|| continent(selected.0).map(|continent| &continent.map))
}

/// Every continent and zone with the selection that shows it.
fn all_maps() -> impl Iterator<Item = ((i32, i32), &'static Zone)> {
    CONTINENTS.iter().zip(1..).flat_map(|(continent, number)| {
        let zones = continent.zones.iter().zip(1..);
        std::iter::once(((number, 0), &continent.map))
            .chain(zones.map(move |(zone, index)| ((number, index), zone)))
    })
}

fn bounds(row: &UiMapAssignment) -> [Point; 4] {
    let pair = |[x, y]: [f32; 2]| (f64::from(x), f64::from(y));
    [row.ui_min, row.ui_max, row.region_min, row.region_max].map(pair)
}

/// World X runs north and world Y runs west; a map runs right and down.
fn project(row: &UiMapAssignment, (x, y): Point) -> Point {
    let [(left, top), (right, bottom), (south, east), (north, west)] = bounds(row);
    let across = (west - y) / (west - east);
    let down = (north - x) / (north - south);
    (left + across * (right - left), top + down * (bottom - top))
}

fn unproject(row: &UiMapAssignment, (across, down): Point) -> Point {
    let [(left, top), (right, bottom), (south, east), (north, west)] = bounds(row);
    let across = (across - left) / (right - left);
    let down = (down - top) / (bottom - top);
    (
        north - down * (north - south),
        west - across * (west - east),
    )
}

/// Where a point of one world is on a UI map, when that map shows it.
fn position_on(ui_map: u32, world_map: i32, point: Point) -> Option<Point> {
    let rows = get_ui_map_assignments(ui_map)?;
    let row = rows.iter().find(|row| {
        let [_, _, (south, east), (north, west)] = bounds(row);
        row.map_id == world_map
            && (south..=north).contains(&point.0)
            && (east..=west).contains(&point.1)
    })?;
    Some(project(row, point))
}

/// The footprint of a zone on its continent map.
fn zone_rect(continent: &Continent, zone: &Zone) -> Option<Rect> {
    let row = get_ui_map_assignments(zone.ui_map)?.first()?;
    let [_, _, south_east, north_west] = bounds(row);
    let on_continent = |point| position_on(continent.map.ui_map, row.map_id, point);
    let (left, top) = on_continent(north_west)?;
    let (right, bottom) = on_continent(south_east)?;
    Some(Rect {
        left,
        top,
        width: right - left,
        height: bottom - top,
    })
}

/// The footprint of a continent on the world map. Outland is on the cosmic map only.
fn continent_rect(continent: &Continent) -> Option<Rect> {
    if continent.world_map == OUTLAND_WORLD_MAP {
        return None;
    }
    let rows = get_ui_map_assignments(WORLD_UI_MAP)?;
    let row = rows.iter().find(|row| row.map_id == continent.world_map)?;
    let [(left, top), (right, bottom), _, _] = bounds(row);
    Some(Rect {
        left,
        top,
        width: right - left,
        height: bottom - top,
    })
}

fn targets(selected: (i32, i32)) -> Vec<Target> {
    if selected == WORLD {
        let continents = CONTINENTS.iter().zip(1..);
        return continents
            .filter_map(|(continent, number)| {
                let rect = continent_rect(continent)?;
                let map = &continent.map;
                Some(Target {
                    selected: (number, 0),
                    map,
                    rect,
                })
            })
            .collect();
    }
    let Some(continent) = continent(selected.0).filter(|_| selected.1 == 0) else {
        return Vec::new();
    };
    let zones = continent.zones.iter().zip(1..);
    zones
        .filter_map(|(map, index)| {
            let rect = zone_rect(continent, map)?;
            Some(Target {
                selected: (selected.0, index),
                map,
                rect,
            })
        })
        .collect()
}

/// Zone rectangles overlap; the one with the most central hit wins (INFERRED).
fn target_at(selected: (i32, i32), point: Point) -> Option<Target> {
    targets(selected)
        .into_iter()
        .filter(|target| target.rect.contains(point))
        .min_by(|a, b| {
            a.rect
                .off_center(point)
                .total_cmp(&b.rect.off_center(point))
        })
}

/// The player's zone is the zone text; `player_map_position` is inside that zone.
fn player_zone(sim: &SimState) -> Option<&'static Zone> {
    let (_, zone) = all_maps().find(|(_, zone)| zone.name == sim.world.zone_name)?;
    Some(zone)
}

pub(crate) fn player_ui_map(sim: &SimState) -> Option<i32> {
    i32::try_from(player_zone(sim)?.ui_map).ok()
}

fn player_position(sim: &SimState, selected: (i32, i32)) -> Option<Point> {
    let row = get_ui_map_assignments(player_zone(sim)?.ui_map)?.first()?;
    let shown = match shown_map(selected) {
        Some(map) => map.ui_map,
        None if selected == WORLD => WORLD_UI_MAP,
        None => return None,
    };
    position_on(shown, row.map_id, unproject(row, sim.player_map_position))
}

fn selected_map(state: &LuaState) -> LuaResult<(i32, i32)> {
    Ok(borrow_state(state)?.wrath_legacy.selected_map)
}

fn show(state: &mut LuaState, selected: (i32, i32)) -> LuaResult<()> {
    {
        let legacy = &mut borrow_state_mut(state)?.wrath_legacy;
        legacy.selected_map = selected;
        legacy.selected_floor = 0;
    }
    redraw(state)
}

fn redraw(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "WORLD_MAP_UPDATE", &[])
}

fn push_names(state: &mut LuaState, zones: impl Iterator<Item = &'static Zone>) -> u32 {
    let mut count = 0;
    for zone in zones {
        let name = create_string(state, zone.name);
        state.push(name);
        count += 1;
    }
    count
}

fn push_numbers(state: &mut LuaState, numbers: &[f64]) -> u32 {
    for &number in numbers {
        state.push(Val::Num(number));
    }
    numbers.len() as u32
}

pub(super) fn get_map_continents(state: &mut LuaState) -> LuaResult<u32> {
    Ok(push_names(
        state,
        CONTINENTS.iter().map(|continent| &continent.map),
    ))
}

pub(super) fn get_map_zones(state: &mut LuaState) -> LuaResult<u32> {
    let number = i32::from_stack(state, 1)?;
    let zones = continent(number).map_or(&[][..], |continent| continent.zones);
    Ok(push_names(state, zones.iter()))
}

pub(super) fn set_map_zoom(state: &mut LuaState) -> LuaResult<u32> {
    let number = i32::from_stack(state, 1)?;
    let zone = Option::<i32>::from_stack(state, 2)?.unwrap_or(0);
    show(state, (number, zone))?;
    Ok(0)
}

/// `SetMapByID(areaID - 1)`. An unknown ID keeps the shown map (INFERRED).
pub(super) fn set_map_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let area_id = i32::from_stack(state, 1)? + 1;
    if let Some((selected, _)) = all_maps().find(|(_, map)| map.area_id == area_id) {
        show(state, selected)?;
    }
    Ok(0)
}

/// A zone without a map shows the world map (INFERRED).
pub(super) fn set_map_to_current_zone(state: &mut LuaState) -> LuaResult<u32> {
    let selected = {
        let sim = borrow_state(state)?;
        all_maps()
            .find(|(_, map)| map.name == sim.world.zone_name)
            .map_or(WORLD, |(selected, _)| selected)
    };
    show(state, selected)?;
    Ok(0)
}

pub(super) fn zoom_out(state: &mut LuaState) -> LuaResult<u32> {
    let (number, zone) = selected_map(state)?;
    let outland = continent(number).is_some_and(|c| c.world_map == OUTLAND_WORLD_MAP);
    let next = match number {
        -1 => return Ok(0),
        0 => COSMIC,
        _ if zone != 0 => (number, 0),
        _ if outland => COSMIC,
        _ => WORLD,
    };
    show(state, next)?;
    Ok(0)
}

pub(super) fn is_zoom_out_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = selected_map(state)? != COSMIC;
    state.push(flag(available));
    Ok(1)
}

pub(super) fn get_current_map_area_id(state: &mut LuaState) -> LuaResult<u32> {
    let area_id = shown_map(selected_map(state)?).map_or(0, |map| map.area_id);
    Ok(push_numbers(state, &[f64::from(area_id)]))
}

/// `GetMapInfo()`: tile folder and texture height; nothing for the world and cosmic maps.
pub(super) fn get_map_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(map) = shown_map(selected_map(state)?) else {
        return Ok(0);
    };
    let file = create_string(state, map.file);
    state.push(file);
    state.push(Val::Num(668.0));
    Ok(2)
}

pub(super) fn process_map_click(state: &mut LuaState) -> LuaResult<u32> {
    let point = (f64::from_stack(state, 1)?, f64::from_stack(state, 2)?);
    if let Some(target) = target_at(selected_map(state)?, point) {
        show(state, target.selected)?;
    }
    Ok(0)
}

/// `name, file, texCoordX, texCoordY, width, height, left, top` of the hovered map.
pub(super) fn update_map_highlight(state: &mut LuaState) -> LuaResult<u32> {
    let point = (f64::from_stack(state, 1)?, f64::from_stack(state, 2)?);
    let Some(target) = target_at(selected_map(state)?, point) else {
        return Ok(0);
    };
    push_names(state, std::iter::once(target.map));
    let file = create_string(state, target.map.file);
    state.push(file);
    let Rect {
        left,
        top,
        width,
        height,
    } = target.rect;
    Ok(2 + push_numbers(state, &[1.0, 1.0, width, height, left, top]))
}

/// The corpse the simulator has placed on the shown map, else (0, 0).
pub(super) fn get_corpse_map_position(state: &mut LuaState) -> LuaResult<u32> {
    push_shown_position(state, |sim| Some(&sim.corpse_map_positions))
}

/// The point where the released spirit of a dead player appears, else (0, 0).
pub(super) fn get_death_release_position(state: &mut LuaState) -> LuaResult<u32> {
    push_shown_position(state, |sim| {
        (sim.player.health <= 0).then_some(&sim.death_release_positions)
    })
}

fn push_shown_position(
    state: &mut LuaState,
    positions: fn(&SimState) -> Option<&HashMap<i32, Point>>,
) -> LuaResult<u32> {
    let (x, y) = {
        let sim = borrow_state(state)?;
        shown_ui_map(&sim)
            .and_then(|map| positions(&sim)?.get(&map).copied())
            .unwrap_or_default()
    };
    Ok(push_numbers(state, &[x, y]))
}

/// `uiMapID` of the continent or zone map that is shown.
pub(crate) fn shown_ui_map(sim: &SimState) -> Option<i32> {
    i32::try_from(shown_map(sim.wrath_legacy.selected_map)?.ui_map).ok()
}

/// (0, 0) hides the unit. Only the player has a modeled Wrath position.
pub(super) fn get_player_map_position(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let selected = selected_map(state)?;
    let position = match unit.as_deref() {
        Some("player") => player_position(&*borrow_state(state)?, selected),
        _ => None,
    };
    let (x, y) = position.unwrap_or_default();
    Ok(push_numbers(state, &[x, y]))
}
