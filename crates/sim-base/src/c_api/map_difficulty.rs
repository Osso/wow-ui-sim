//! The difficulties of the instance that the adventure journal shows, from the `MapDifficulty` table of
//! the client.

use std::sync::OnceLock;

use crate::c_api::helpers::csv_fields;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAP_DIFFICULTY_CSV: &str = if cfg!(feature = "client-wowforever") {
    include_str!("../../../../data/blizzard/db2/wowforever-1.60.1.71619/MapDifficulty.csv")
} else if cfg!(feature = "client-mists") {
    include_str!("../../../../data/blizzard/db2/mists-5.5.4.70268/MapDifficulty.csv")
} else {
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70961/MapDifficulty.csv")
};

#[derive(Clone, Copy)]
struct MapDifficulty {
    map_id: u32,
    difficulty_id: i16,
    content_tuning_id: u32,
    #[cfg(feature = "retail-12-1-5")]
    item_context: u8,
}

pub fn selected_instance_has_difficulty(state: &LuaState, difficulty_id: i32) -> LuaResult<bool> {
    Ok(selected_row(state, difficulty_id)?.is_some())
}

/// The content tuning of the selected instance at the selected difficulty, 0 without one. UNKNOWN: the second
/// difficulty that the client tries when the instance lacks the selected one (clean room 657, 11).
pub fn selected_content_tuning(state: &LuaState) -> LuaResult<u32> {
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    content_tuning_at(state, difficulty as i32)
}

/// The content tuning of the selected instance at a difficulty, 0 without one.
pub fn content_tuning_at(state: &LuaState, difficulty_id: i32) -> LuaResult<u32> {
    let row = selected_row(state, difficulty_id)?;
    Ok(row.map_or(0, |row| row.content_tuning_id))
}

#[cfg(feature = "retail-12-1-5")]
const DIFFICULTY_CSV: &str =
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70961/Difficulty.csv");

/// The creation context of the loot in the selected instance: that of the map when it has one, else
/// that of the difficulty. VERIFIED on Retail (clean-room answer 683); the meaning of the column of
/// the map is INFERRED. Gap: the context picker of the map.
#[cfg(feature = "retail-12-1-5")]
pub fn selected_item_context(state: &LuaState, difficulty_id: i32) -> LuaResult<u8> {
    use crate::c_api::item_descriptor::trees::NO_CONTEXT;

    let of_map = selected_row(state, difficulty_id)?.map_or(0, |row| row.item_context);
    let context = if of_map == 0 {
        difficulty_context(difficulty_id)
    } else {
        of_map
    };
    Ok(if context == NO_CONTEXT { 0 } else { context })
}

#[cfg(feature = "retail-12-1-5")]
fn difficulty_context(difficulty_id: i32) -> u8 {
    let mut rows = DIFFICULTY_CSV.lines().skip(1).map(csv_fields);
    let row = rows.find(|fields| parse_field::<i32>(fields, 0) == difficulty_id);
    row.map_or(0, |fields| parse_field::<u8>(&fields, 9))
}

fn selected_row(state: &LuaState, difficulty_id: i32) -> LuaResult<Option<&'static MapDifficulty>> {
    let instance_id = borrow_state(state)?.encounter_journal.current_instance;
    let Some(instance) = crate::encounter_journal_data::instance_by_id(instance_id) else {
        return Ok(None);
    };
    Ok(map_difficulties()
        .iter()
        .find(|row| row.map_id == instance.map_id && i32::from(row.difficulty_id) == difficulty_id))
}

fn map_difficulties() -> &'static [MapDifficulty] {
    static ROWS: OnceLock<Vec<MapDifficulty>> = OnceLock::new();
    ROWS.get_or_init(|| {
        MAP_DIFFICULTY_CSV
            .lines()
            .skip(1)
            .filter(|line| !line.is_empty())
            .map(|line| {
                let fields = csv_fields(line);
                MapDifficulty {
                    difficulty_id: parse_field::<i16>(&fields, 2),
                    map_id: parse_field::<u32>(&fields, 11),
                    content_tuning_id: parse_field::<u32>(&fields, 9),
                    #[cfg(feature = "retail-12-1-5")]
                    item_context: parse_field::<u8>(&fields, 6),
                }
            })
            .collect()
    })
}

fn parse_field<T>(fields: &[&str], index: usize) -> T
where
    T: std::str::FromStr,
    T::Err: std::fmt::Debug,
{
    fields[index]
        .parse()
        .unwrap_or_else(|error| panic!("invalid Encounter Journal DB2 field {index}: {error:?}"))
}
