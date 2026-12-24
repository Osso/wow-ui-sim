//! Zone position data: a grid of 128 x 128 area IDs for each world map that has one.
//!
//! `C_Map.GetMapInfoAtPosition` converts the UI position to a world position, reads the
//! area of the grid cell and takes the map assigned to that area. VERIFIED for Forever,
//! Mists and Retail by static analysis (clean-room answer 138); INFERRED for Era and
//! Anniversary. The generated tables do not model related world maps.
use std::collections::HashMap;
use std::sync::OnceLock;

use super::assignment_choice::{Candidate, NO_AREA, Point, choose, single};
use super::assignments::{Assignment, assignments, rows_of};
use super::map_rects::map_link;
use crate::client_map_tables as tables;
use crate::lua_api::SimState;

const CELLS_PER_SIDE: usize = 128;
/// 1 / 34133.33 yards, the side of a world map.
const MAPS_PER_YARD: f32 = 0.000_029_296_876;
/// 128 / 34133.33 yards.
const CELLS_PER_YARD: f32 = 0.003_750_000_1;

/// `UIMapType` Cosmic and World: no candidate for an area.
const TYPES_WITHOUT_AREA: std::ops::RangeInclusive<i32> = 0..=1;
/// Maps of a higher `UiMap.System` are no candidates.
const LAST_SYSTEM: i32 = 3;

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
    systems: HashMap<i32, i32>,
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
            systems: tables::map_systems().collect(),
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

    fn system(&self, ui_map: i32) -> i32 {
        self.systems.get(&ui_map).copied().unwrap_or(0)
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
fn row_at(ui_map: i32, (x, y): Point) -> Option<&'static Assignment> {
    let center_distance = |row: &Assignment| {
        let (min, max) = (single(row.ui_min), single(row.ui_max));
        let dx = (min.0 + max.0) / 2.0 - x;
        let dy = (min.1 + max.1) / 2.0 - y;
        dx * dx + dy * dy
    };
    rows_of(ui_map)
        .filter(|row| contains(single(row.ui_min), single(row.ui_max), (x, y)))
        .min_by(|a, b| center_distance(a).total_cmp(&center_distance(b)))
}

/// The accepted rows in file order, all at one area depth.
fn rows_where(
    accepts: impl Fn(&Assignment) -> bool,
    area_depth: u32,
) -> impl Iterator<Item = Candidate<'static>> {
    assignments()
        .iter()
        .filter(move |row| accepts(row))
        .map(move |row| Candidate { row, area_depth })
}

/// A UI position on a map whose world map has zone position data.
pub(super) struct ZonePosition {
    queried: i32,
    queried_parent: i32,
    grid: &'static Grid,
    world: Point,
}

impl ZonePosition {
    pub(super) fn find(queried: i32, queried_parent: i32, point: (f64, f64)) -> Option<Self> {
        let point = single(point);
        let row = row_at(queried, point)?;
        Some(Self {
            queried,
            queried_parent,
            grid: ZoneTables::get().grid(row.continent)?,
            world: world_position(row, point),
        })
    }

    /// The map of the area at the position. An empty cell and an area without a map
    /// give nothing; there is no return to the rectangles.
    pub(super) fn map(&self, sim: &SimState) -> Option<i32> {
        let area = cell_area(&self.grid.runs, world_cell(self.world)?);
        self.map_below(sim, self.assigned_map(sim, area)?)
    }

    /// The map assigned to the area, to one of its parent areas or to its world map.
    fn assigned_map(&self, sim: &SimState, area: i32) -> Option<i32> {
        let tables = ZoneTables::get();
        let world_map = tables.area(area)?.world_map;
        let areas = (0..).zip(tables.ancestry(area)).flat_map(|(depth, id)| {
            rows_where(
                move |row| row.area == id && (row.continent == world_map || row.continent < 0),
                depth,
            )
        });
        let world = rows_where(
            move |row| row.area == 0 && row.continent == world_map,
            NO_AREA,
        );
        let candidates = areas
            .chain(world)
            .filter(|candidate| self.is_candidate(sim, candidate.row.ui_map));
        choose(candidates, self.world).map(|row| row.ui_map)
    }

    fn is_candidate(&self, sim: &SimState, ui_map: i32) -> bool {
        let tables = ZoneTables::get();
        let system = tables.system(ui_map);
        let same_system = system <= LAST_SYSTEM && system == tables.system(self.queried);
        let has_area = |map_type| !TYPES_WITHOUT_AREA.contains(&map_type);
        same_system && map_link(sim, ui_map).is_some_and(|map| has_area(map.map_type))
    }

    /// Go up from `ui_map` to the map whose parent is the queried map or the parent of
    /// the queried map. The result can be the queried map itself or a map beside it.
    fn map_below(&self, sim: &SimState, ui_map: i32) -> Option<i32> {
        let parent_of = |id: &i32| map_link(sim, *id).map(|map| map.parent);
        let is_below = |parent| [self.queried, self.queried_parent].contains(&parent);
        // The catalog size bounds the walk, so a cycle ends.
        std::iter::successors(Some(ui_map), parent_of)
            .take(sim.maps.len())
            .find(|id| parent_of(id).is_some_and(is_below))
    }
}

#[cfg(test)]
#[path = "zone_grid_tests.rs"]
mod tests;
