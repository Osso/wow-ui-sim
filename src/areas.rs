//! The areas of the client and the area at the start place of the player.
//! See `docs/specs/zone-text.md`; `tools/gen_areas.py` writes the tables.

macro_rules! area_table {
    ($file:literal) => {
        include_str!(concat!("../data/areas/", $file))
    };
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
mod tables {
    pub(super) const AREAS: &str = area_table!("era.tsv");
    pub(super) const START_TILE: &str = area_table!("era-start.tsv");
}
#[cfg(feature = "client-wowforever")]
mod tables {
    pub(super) const AREAS: &str = area_table!("wowforever.tsv");
    pub(super) const START_TILE: &str = area_table!("wowforever-start.tsv");
}
#[cfg(feature = "client-mists")]
mod tables {
    pub(super) const AREAS: &str = area_table!("mists.tsv");
    pub(super) const START_TILE: &str = area_table!("mists-start.tsv");
}
#[cfg(feature = "retail-12-1-5")]
mod tables {
    pub(super) const AREAS: &str = area_table!("retail.tsv");
    pub(super) const START_TILE: &str = area_table!("retail-start.tsv");
}
#[cfg(feature = "client-wrath")]
mod tables {
    pub(super) const AREAS: &str = area_table!("wrath.tsv");
}

/// A zone and the subzone in it; the subzone is empty when the place has none.
pub(crate) struct Place {
    pub zone_id: i32,
    pub zone_name: &'static str,
    pub sub_zone_name: &'static str,
}

impl Place {
    /// Makes this the place of the player. Gives the event of the change.
    pub(crate) fn enter(
        self,
        world: &mut crate::lua_api::state::WorldState,
    ) -> Option<&'static str> {
        let is_new_zone = world.zone_id != self.zone_id;
        let is_new_sub_zone = world.sub_zone_name != self.sub_zone_name;
        world.zone_id = self.zone_id;
        world.zone_name = self.zone_name.into();
        world.sub_zone_name = self.sub_zone_name.into();
        match (is_new_zone, is_new_sub_zone) {
            (true, _) => Some("ZONE_CHANGED_NEW_AREA"),
            (false, true) => Some("ZONE_CHANGED"),
            (false, false) => None,
        }
    }
}

struct Area {
    id: i32,
    parent: i32,
    is_sub_zone: bool,
    name: &'static str,
}

fn number<T: std::str::FromStr>(text: &str) -> T {
    text.parse()
        .unwrap_or_else(|_| panic!("area table: {text:?} is not a number"))
}

fn area(id: i32) -> Option<Area> {
    let key = id.to_string();
    let row = tables::AREAS
        .lines()
        .find_map(|line| line.strip_prefix(key.as_str())?.strip_prefix('\t'))?;
    let mut columns = row.split('\t');
    Some(Area {
        id,
        parent: number(columns.next()?),
        is_sub_zone: columns.next()? == "1",
        name: own_name(id, columns.next())?,
    })
}

#[cfg(not(feature = "retail-12-1-5"))]
fn own_name(_id: i32, column: Option<&'static str>) -> Option<&'static str> {
    column
}

/// The name of an `AreaTable` ID.
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
)))]
pub(crate) fn area_name(id: i32) -> Option<&'static str> {
    area(id).map(|area| area.name)
}

#[cfg(feature = "retail-12-1-5")]
fn own_name(id: i32, _column: Option<&'static str>) -> Option<&'static str> {
    area_name(id)
}

/// The name of an `AreaTable` ID.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn area_name(id: i32) -> Option<&'static str> {
    sim_data_profile::area_names_retail::get_area_name(u32::try_from(id).ok()?)
}

/// The place of an `AreaTable` ID. The zone is the first area without the subzone flag, from
/// the area up through its parents.
pub(crate) fn place(area_id: i32) -> Option<Place> {
    let start = area(area_id)?;
    let start_name = start.name;
    let mut zone = start;
    while zone.is_sub_zone {
        let Some(parent) = area(zone.parent) else {
            break;
        };
        zone = parent;
    }
    Some(Place {
        zone_id: zone.id,
        zone_name: zone.name,
        sub_zone_name: if zone.id == area_id { "" } else { start_name },
    })
}

/// The place at the start position of the player.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn start_place() -> Place {
    start_area()
        .and_then(place)
        .expect("the start position is in the terrain file of the start table")
}

/// The city model has the district names (`WMOAreaTable` 14392, parent area 1519), not
/// `AreaTable`. That the player starts in this district is an authored choice.
#[cfg(feature = "client-wrath")]
pub(crate) fn start_place() -> Place {
    Place {
        sub_zone_name: "Trade District",
        ..place(1519).expect("Stormwind City is an area")
    }
}

/// The area ID of the terrain piece at the start position.
#[cfg(not(feature = "client-wrath"))]
fn start_area() -> Option<i32> {
    let (world_map, position) = crate::c_api::c_map::start_world_position()?;
    let (file, piece) = terrain_piece(position);
    let mut lines = tables::START_TILE.lines();
    let header: Vec<i32> = lines.next()?.split('\t').map(number).collect();
    if header != [world_map, file.0, file.1] {
        return None;
    }
    lines
        .filter_map(|line| line.split_once('\t'))
        .take_while(|(first_piece, _)| number::<i32>(first_piece) <= piece)
        .last()
        .map(|(_, area)| number(area))
}

/// The column and row of the terrain file at a world position, and the index of the piece
/// in it. A file covers 533.33 yards with 16 x 16 pieces; world X grows to the north and
/// world Y to the west.
#[cfg(not(feature = "client-wrath"))]
fn terrain_piece((world_x, world_y): (f32, f32)) -> ((i32, i32), i32) {
    const PIECES: i32 = 16;
    const PIECE_YARDS: f32 = 1600.0 / 48.0;
    let piece = |world: f32| (32.0 * PIECES as f32 - world / PIECE_YARDS) as i32;
    let (column, row) = (piece(world_y), piece(world_x));
    (
        (column / PIECES, row / PIECES),
        row % PIECES * PIECES + column % PIECES,
    )
}

#[cfg(test)]
#[path = "areas_tests.rs"]
mod tests;
