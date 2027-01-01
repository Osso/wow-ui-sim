//! Zone position data: a grid of 128 x 128 area IDs for each world map that has one.
//!
//! `C_Map.GetMapInfoAtPosition` converts the UI position to a world position, reads the
//! area of the grid cell and takes the map assigned to that area. VERIFIED for Forever,
//! Mists and Retail by static analysis (clean-room answer 138); INFERRED for Era and
//! Anniversary. The generated tables do not model related world maps.
use std::sync::OnceLock;

use super::assignment_choice::{
    Candidate, Point, choose, is_candidate_map, is_inside, single, world_map_rows,
};
use super::assignments::{Assignment, assignments, map_system};
use super::map_rects::map_link;
use super::world_position::{contains, row_at, world_position};
use crate::client_map_tables as tables;
use crate::lua_api::SimState;

const CELLS_PER_SIDE: usize = 128;
/// 1 / 34133.33 yards, the side of a world map.
const MAPS_PER_YARD: f32 = 0.000_029_296_876;
/// 128 / 34133.33 yards.
const CELLS_PER_YARD: f32 = 0.003_750_000_1;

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
        })
    }

    fn grid(&self, world_map: i32) -> Option<&Grid> {
        self.grids.iter().find(|grid| grid.world_map == world_map)
    }

    fn area(&self, id: i32) -> Option<&Area> {
        let index = self.areas.binary_search_by_key(&id, |area| area.id).ok()?;
        Some(&self.areas[index])
    }

    /// The area itself, then its known parents.
    fn ancestry(&self, id: i32) -> impl Iterator<Item = i32> {
        let parent = |id: &i32| Some(self.area(self.area(*id)?.parent)?.id);
        std::iter::successors(Some(id), parent)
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

/// The map row assigned to the area, to one of its parent areas or to its world map, that
/// contains the world position.
pub(super) fn area_row(
    sim: &SimState,
    (world_map, world): (i32, Point),
    area: i32,
    system: i32,
) -> Option<&'static Assignment> {
    let areas = (0..)
        .zip(ZoneTables::get().ancestry(area))
        .flat_map(|(depth, id)| {
            rows_where(
                move |row| row.area == id && (row.continent == world_map || row.continent < 0),
                depth,
            )
        });
    let candidates = areas
        .filter(|candidate| is_candidate_map(sim, candidate.row.ui_map, system))
        .chain(world_map_rows(sim, world_map, system));
    choose(candidates, world).filter(|row| is_inside(row, world))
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
        let row = row_at(queried, point).filter(|row| contains(row, point))?;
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
        let world_map = ZoneTables::get().area(area)?.world_map;
        let row = area_row(sim, (world_map, self.world), area, map_system(self.queried))?;
        self.map_below(sim, row.ui_map)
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
