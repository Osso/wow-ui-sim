//! The difficulties of the instance that the adventure journal shows, from the `MapDifficulty` table of
//! the client.

use std::sync::OnceLock;

use crate::c_api::helpers::csv_fields;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const MAP_DIFFICULTY_CSV: &str = if cfg!(feature = "client-wowforever") {
    include_str!("../../data/db2/wowforever-1.60.1.70707/MapDifficulty.csv")
} else if cfg!(feature = "client-mists") {
    include_str!("../../data/db2/mists-5.5.4.70268/MapDifficulty.csv")
} else {
    include_str!("../../data/db2/retail-12.1.5.70961/MapDifficulty.csv")
};

#[derive(Clone, Copy)]
struct MapDifficulty {
    map_id: u32,
    difficulty_id: i16,
}

pub(crate) fn selected_instance_has_difficulty(
    state: &LuaState,
    difficulty_id: i32,
) -> LuaResult<bool> {
    let instance_id = borrow_state(state)?.encounter_journal.current_instance;
    let Some(instance) = crate::encounter_journal_data::instance_by_id(instance_id) else {
        return Ok(false);
    };
    Ok(map_difficulties()
        .iter()
        .any(|row| row.map_id == instance.map_id && i32::from(row.difficulty_id) == difficulty_id))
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
