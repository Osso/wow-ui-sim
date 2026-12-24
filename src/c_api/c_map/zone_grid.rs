//! Zone position data: a grid of 128 x 128 area IDs for each world map that has one.
//!
//! `C_Map.GetMapInfoAtPosition` converts the UI position to a world position, reads the
//! area of the grid cell and takes the map assigned to that area. VERIFIED for Forever,
//! Mists and Retail by static analysis (clean-room answer 138); INFERRED for Era and
//! Anniversary. The grids name no related world map: all parents in `Map` are -1.
use std::cmp::Ordering;
use std::sync::OnceLock;

use super::assignments::{Assignment, assignments};
use crate::client_map_tables as tables;
use crate::lua_api::SimState;
use crate::lua_api::state::MapData;

/// World X (to the north) and Y (to the west) in yards, or a UI position.
type Point = (f32, f32);

const CELLS_PER_SIDE: usize = 128;
/// 1 / 34133.33 yards, the side of a world map.
const MAPS_PER_YARD: f32 = 0.000_029_296_876;
/// 128 / 34133.33 yards.
const CELLS_PER_YARD: f32 = 0.003_750_000_1;

/// `UIMapType` Cosmic and World: no candidate for an area.
const TYPES_WITHOUT_AREA: std::ops::RangeInclusive<i32> = 0..=1;

/// Equal cells from `first_cell` to the next run, in row-major order.
#[derive(Clone, Copy)]
struct Run {
    first_cell: usize,
    area: i32,
}

struct Grid {
    world_map: i32,
    runs: Vec<Run>,
}

struct Area {
    id: i32,
    world_map: i32,
    parent: i32,
}

struct ZoneTables {
    grids: Vec<Grid>,
    /// Sorted by ID.
    areas: Vec<Area>,
    /// `UiMap.System` by UI map.
    systems: Vec<(i32, i32)>,
}

impl ZoneTables {
    fn get() -> &'static Self {
        static TABLES: OnceLock<ZoneTables> = OnceLock::new();
        TABLES.get_or_init(|| Self {
            grids: parse_grids(),
            areas: tables::rows(tables::ZONE_POSITION_AREAS)
                .map(|row| Area {
                    id: tables::number(&row, 0),
                    world_map: tables::number(&row, 1),
                    parent: tables::number(&row, 2),
                })
                .collect(),
            systems: tables::rows(tables::UI_MAP)
                .map(|row| (tables::number(&row, 1), tables::number(&row, 4)))
                .collect(),
        })
    }

    fn grid(&self, world_map: i32) -> Option<&Grid> {
        self.grids.iter().find(|grid| grid.world_map == world_map)
    }

    fn area(&self, id: i32) -> Option<&Area> {
        let index = self.areas.binary_search_by_key(&id, |area| area.id).ok()?;
        Some(&self.areas[index])
    }

    /// The area itself, then its parents.
    fn ancestry(&self, id: i32) -> impl Iterator<Item = i32> {
        std::iter::successors(self.area(id), |area| self.area(area.parent)).map(|area| area.id)
    }

    fn system(&self, ui_map: i32) -> Option<i32> {
        let row = self.systems.iter().find(|(id, _)| *id == ui_map)?;
        Some(row.1)
    }
}

fn parse_grids() -> Vec<Grid> {
    let mut grids: Vec<Grid> = Vec::new();
    for row in tables::rows(tables::ZONE_POSITION_RUNS) {
        let world_map = tables::number(&row, 0);
        if grids.last().is_none_or(|grid| grid.world_map != world_map) {
            let runs = Vec::new();
            grids.push(Grid { world_map, runs });
        }
        if let Some(grid) = grids.last_mut() {
            grid.runs.push(Run {
                first_cell: tables::number(&row, 1),
                area: tables::number(&row, 2),
            });
        }
    }
    grids
}

fn contains(min: Point, max: Point, (x, y): Point) -> bool {
    (min.0..=max.0).contains(&x) && (min.1..=max.1).contains(&y)
}

fn center_distance_squared(min: Point, max: Point, (x, y): Point) -> f32 {
    let dx = (min.0 + max.0) * 0.5 - x;
    let dy = (min.1 + max.1) * 0.5 - y;
    dx * dx + dy * dy
}

fn single((x, y): (f64, f64)) -> Point {
    (x as f32, y as f32)
}

/// World X falls with UI y, world Y with UI x.
fn world_position(row: &Assignment, (x, y): Point) -> Point {
    let (ui_min, ui_max) = (single(row.ui_min), single(row.ui_max));
    let (region_min, region_max) = (single(row.region_min), single(row.region_max));
    let tx = (x - ui_min.0) / (ui_max.0 - ui_min.0);
    let ty = (y - ui_min.1) / (ui_max.1 - ui_min.1);
    (
        (1.0 - ty) * region_max.0 + ty * region_min.0,
        (1.0 - tx) * region_max.1 + tx * region_min.1,
    )
}

/// Row-major cell of a world position; `None` outside the world map.
fn world_cell((x, y): Point) -> Option<usize> {
    let on_map = |yards: f32| {
        let offset = yards * MAPS_PER_YARD;
        offset > -0.5 && offset <= 0.5
    };
    let cell = |yards: f32| (64.0 - yards * CELLS_PER_YARD) as usize;
    (on_map(x) && on_map(y)).then(|| cell(x) * CELLS_PER_SIDE + cell(y))
}

/// The area of a cell; 0 for an empty cell.
fn cell_area(runs: &[Run], cell: usize) -> i32 {
    let next = runs.partition_point(|run| run.first_cell <= cell);
    runs[next - 1].area
}

/// The row of the queried map that contains the UI position and has the nearest center.
fn row_at(ui_map: i32, point: Point) -> Option<&'static Assignment> {
    let center_distance =
        |row: &Assignment| center_distance_squared(single(row.ui_min), single(row.ui_max), point);
    assignments()
        .iter()
        .filter(|row| row.ui_map == ui_map)
        .filter(|row| contains(single(row.ui_min), single(row.ui_max), point))
        .min_by(|a, b| center_distance(a).total_cmp(&center_distance(b)))
}

/// A UI position on a map whose world map has zone position data.
pub(super) struct ZonePosition<'a> {
    queried: &'a MapData,
    grid: &'static Grid,
    world: Point,
}

impl<'a> ZonePosition<'a> {
    pub(super) fn find(queried: &'a MapData, point: (f64, f64)) -> Option<Self> {
        let point = single(point);
        let row = row_at(queried.ui_map_id, point)?;
        Some(Self {
            queried,
            grid: ZoneTables::get().grid(row.continent)?,
            world: world_position(row, point),
        })
    }

    /// The map of the area at the position. An empty cell and an area without a map
    /// give nothing; there is no return to the rectangles.
    pub(super) fn map<'s>(&self, sim: &'s SimState) -> Option<&'s MapData> {
        let area = cell_area(&self.grid.runs, world_cell(self.world)?);
        map_below(sim, self.queried, self.assigned_map(sim, area)?)
    }

    /// The map assigned to the area, one of its parent areas, or the world map of the area.
    fn assigned_map(&self, sim: &SimState, area: i32) -> Option<i32> {
        let tables = ZoneTables::get();
        let world_map = tables.area(area)?.world_map;
        let ancestry: Vec<i32> = tables.ancestry(area).collect();
        let candidates = assignments()
            .iter()
            .filter(|row| is_candidate(sim, tables, self.queried, row.ui_map))
            .filter_map(|row| Candidate::new(row, &ancestry, world_map, self.world));
        winner(candidates, self.world).map(|row| row.ui_map)
    }
}

/// An assignment row that belongs to the sampled area.
struct Candidate<'r> {
    row: &'r Assignment,
    /// The world region contains the position, edges included.
    inside: bool,
    /// Steps from the sampled area up to the assigned one; the maximum without an area.
    depth: usize,
    /// 0 for the world map of the area, 3 for a row that names no world map.
    world_rank: u8,
}

impl<'r> Candidate<'r> {
    fn new(row: &'r Assignment, ancestry: &[i32], world_map: i32, world: Point) -> Option<Self> {
        let depth = match row.area {
            0 => usize::MAX,
            assigned => ancestry.iter().position(|&id| id == assigned)?,
        };
        let world_rank = match row.continent {
            same if same == world_map => 0,
            ..0 => 3,
            _ => return None,
        };
        let inside = contains(single(row.region_min), single(row.region_max), world);
        Some(Self {
            row,
            inside,
            depth,
            world_rank,
        })
    }

    /// `Less` when this candidate goes before the other one. VERIFIED for Forever, Mists
    /// and Retail (clean-room answer 142); INFERRED for Era and Anniversary.
    fn rank(&self, other: &Self, world: Point) -> Ordering {
        let order_index = if self.row.ui_map == other.row.ui_map {
            self.row.order_index.cmp(&other.row.order_index)
        } else {
            Ordering::Equal
        };
        let region = || {
            if self.inside && other.inside {
                rank_regions(self.row, other.row, world)
            } else {
                Ordering::Equal
            }
        };
        let inside_first = other.inside.cmp(&self.inside);
        inside_first
            .then(order_index)
            .then(self.depth.cmp(&other.depth))
            .then(self.world_rank.cmp(&other.world_rank))
            .then_with(region)
    }
}

/// Smaller scale, then nearer region center.
fn rank_regions(a: &Assignment, b: &Assignment, world: Point) -> Ordering {
    let scale = match (world_scale(a), world_scale(b)) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        _ => Ordering::Equal,
    };
    let distance = |row: &Assignment| {
        center_distance_squared(single(row.region_min), single(row.region_max), world)
    };
    scale.then_with(|| distance(a).total_cmp(&distance(b)))
}

/// World X width for each unit of UI X width; `None` without a UI width.
fn world_scale(row: &Assignment) -> Option<f32> {
    let ui_width = single(row.ui_max).0 - single(row.ui_min).0;
    let world_width = single(row.region_max).0 - single(row.region_min).0;
    (ui_width > f32::EPSILON).then(|| world_width.max(0.0) / ui_width)
}

/// The best row, or nothing when it does not contain the position. Each candidate is
/// compared with the current winner, and the first of two equal ones stays.
fn winner<'r>(
    candidates: impl Iterator<Item = Candidate<'r>>,
    world: Point,
) -> Option<&'r Assignment> {
    let best = candidates.min_by(|a, b| a.rank(b, world))?;
    best.inside.then_some(best.row)
}

fn is_candidate(sim: &SimState, tables: &ZoneTables, queried: &MapData, ui_map: i32) -> bool {
    let same_system = tables.system(ui_map) == tables.system(queried.ui_map_id);
    let map = sim.maps.get(&ui_map);
    same_system && map.is_some_and(|map| !TYPES_WITHOUT_AREA.contains(&map.map_type))
}

/// Go up from `ui_map` to the map whose parent is the queried map or the parent of the
/// queried map. The result can be the queried map itself or a map beside it.
fn map_below<'s>(sim: &'s SimState, queried: &MapData, ui_map: i32) -> Option<&'s MapData> {
    // The catalog size bounds the walk, so a cycle ends.
    std::iter::successors(sim.maps.get(&ui_map), |map| {
        sim.maps.get(&map.parent_map_id)
    })
    .take(sim.maps.len())
    .find(|map| [queried.ui_map_id, queried.parent_map_id].contains(&map.parent_map_id))
}

#[cfg(test)]
#[path = "zone_grid_tests.rs"]
mod tests;
