//! The difficulties of the instance that the adventure journal shows, from the `MapDifficulty` table of
//! the client.

use std::sync::OnceLock;

use crate::c_api::helpers::csv_fields;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAP_DIFFICULTY_CSV: &str = if cfg!(feature = "client-wowforever") {
    include_str!("../../../../data/db2/wowforever-1.60.1.70707/MapDifficulty.csv")
} else if cfg!(feature = "client-mists") {
    include_str!("../../../../data/db2/mists-5.5.4.70268/MapDifficulty.csv")
} else {
    include_str!("../../../../data/db2/retail-12.1.5.70961/MapDifficulty.csv")
};

#[derive(Clone, Copy)]
struct MapDifficulty {
    map_id: u32,
    difficulty_id: i16,
    content_tuning_id: u32,
}

pub(crate) fn selected_instance_has_difficulty(
    state: &LuaState,
    difficulty_id: i32,
) -> LuaResult<bool> {
    Ok(selected_row(state, difficulty_id)?.is_some())
}

/// The content tuning of the selected instance at the selected difficulty, 0 without one. UNKNOWN: the second
/// difficulty that the client tries when the instance lacks the selected one (clean room 657, 11).
pub(crate) fn selected_content_tuning(state: &LuaState) -> LuaResult<u32> {
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    let row = selected_row(state, difficulty as i32)?;
    Ok(row.map_or(0, |row| row.content_tuning_id))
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
