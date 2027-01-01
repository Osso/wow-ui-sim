pub mod zones;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use zones::{CONTINENTS, Continent, Zone};

pub fn continent(number: i32) -> Option<&'static Continent> {
    let index = usize::try_from(number - 1).ok()?;
    CONTINENTS.get(index)
}

fn shown_zone((number, index): (i32, i32)) -> Option<&'static Zone> {
    let zones = continent(number)?.zones;
    zones.get(usize::try_from(index - 1).ok()?)
}

/// The continent or zone map that is shown. The world and cosmic maps are neither.
pub fn shown_map(selected: (i32, i32)) -> Option<&'static Zone> {
    shown_zone(selected).or_else(|| continent(selected.0).map(|continent| &continent.map))
}

/// Every continent and zone with the selection that shows it.
pub fn all_maps() -> impl Iterator<Item = ((i32, i32), &'static Zone)> {
    CONTINENTS.iter().zip(1..).flat_map(|(continent, number)| {
        let zones = continent.zones.iter().zip(1..);
        std::iter::once(((number, 0), &continent.map))
            .chain(zones.map(move |(zone, index)| ((number, index), zone)))
    })
}

/// The player's zone is the zone text; `player_map_position` is inside that zone.
pub fn player_zone(sim: &SimState) -> Option<&'static Zone> {
    let (_, zone) = all_maps().find(|(_, zone)| zone.name == sim.world.zone_name)?;
    Some(zone)
}

pub fn player_ui_map(sim: &SimState) -> Option<i32> {
    i32::try_from(player_zone(sim)?.ui_map).ok()
}

pub fn selected_map(state: &LuaState) -> LuaResult<(i32, i32)> {
    Ok(borrow_state(state)?.wrath_legacy.selected_map)
}

pub fn push_numbers(state: &mut LuaState, numbers: &[f64]) -> u32 {
    for &number in numbers {
        state.push(Val::Num(number));
    }
    numbers.len() as u32
}
