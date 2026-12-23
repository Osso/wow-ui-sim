//! `GetDifficultyInfo` and `IsLegacyDifficulty` over the `Difficulty` DB2 export of the
//! active client: Retail 12.1.5.70961, Mists 5.5.4.71089, Era 1.15.9.70576, Anniversary
//! 2.5.6.70577.
//!
//! Name, instance type, toggle difficulty and player counts are DB2 columns.
//! INFERRED: R88g9 (native evidence pending): the bool returns read the
//! `Flags` column with the TrinityCore `DifficultyFlags` bit names below, the
//! instance type uses the `GetInstanceInfo` type strings, a zero
//! `ToggleDifficultyID` returns nil, and an unknown difficulty returns nothing.
//! VERIFIED for Mists (clean room answer 112): the type strings, the nil toggle, `CAN_SELECT`
//! as value 11, and the fixed IDs of challenge mode and LFR.

use std::sync::OnceLock;

use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

macro_rules! difficulty_csv {
    ($build:literal) => {
        include_str!(concat!(
            env!("WOW_UI_SIM_SOURCE_ROOT"),
            "/data/db2/",
            $build,
            "/Difficulty.csv"
        ))
    };
}

#[cfg(feature = "client-retail")]
const DIFFICULTY_CSV: &str = difficulty_csv!("retail-12.1.5.70961");
#[cfg(feature = "client-mists")]
const DIFFICULTY_CSV: &str = difficulty_csv!("mists-5.5.4.71089");
#[cfg(feature = "client-era")]
const DIFFICULTY_CSV: &str = difficulty_csv!("era-1.15.9.70576");
#[cfg(feature = "client-anniversary")]
const DIFFICULTY_CSV: &str = difficulty_csv!("anniversary-2.5.6.70577");

const HEROIC_STYLE_LOCKOUTS: u32 = 0x01;
#[cfg(not(feature = "client-retail"))]
const DEFAULT: u32 = 0x02;
const CAN_SELECT: u32 = 0x04;
#[cfg(feature = "client-retail")]
const CHALLENGE_MODE: u32 = 0x08;
#[cfg(feature = "client-retail")]
const LFG_ONLY: u32 = 0x10;
const LEGACY: u32 = 0x20;
const DISPLAY_HEROIC: u32 = 0x40;
const DISPLAY_MYTHIC: u32 = 0x80;

const INSTANCE_TYPES: [&str; 6] = ["none", "party", "raid", "pvp", "arena", "scenario"];

pub(crate) struct Difficulty {
    pub(crate) id: i32,
    pub(crate) name: String,
    instance_type: usize,
    min_players: i32,
    max_players: i32,
    flags: u32,
    toggle_id: i32,
}

impl Difficulty {
    #[cfg(feature = "client-retail")]
    fn is_challenge_mode(&self) -> bool {
        self.flags & CHALLENGE_MODE != 0
    }

    #[cfg(feature = "client-retail")]
    fn is_lfr(&self) -> bool {
        self.flags & LFG_ONLY != 0
    }

    #[cfg(not(feature = "client-retail"))]
    fn is_challenge_mode(&self) -> bool {
        self.id == 8
    }

    #[cfg(not(feature = "client-retail"))]
    fn is_lfr(&self) -> bool {
        matches!(self.id, 7 | 17)
    }
}

#[cfg(not(feature = "client-retail"))]
impl Difficulty {
    pub(crate) fn is_user_selectable(&self) -> bool {
        self.flags & CAN_SELECT != 0
    }

    pub(crate) fn is_raid(&self) -> bool {
        INSTANCE_TYPES.get(self.instance_type) == Some(&"raid")
    }
}

/// The last raid row that is marked as default, or 0. INFERRED for Mists (clean room answer
/// 112): rows 3 and 4 are both marked, and the client reads the rows in ascending order.
#[cfg(not(feature = "client-retail"))]
pub(crate) fn default_raid_difficulty_id() -> i32 {
    difficulties()
        .iter()
        .filter(|row| row.is_raid() && row.flags & DEFAULT != 0)
        .map(|row| row.id)
        .max()
        .unwrap_or(0)
}

fn parse_row(line: &str) -> Difficulty {
    let fields: Vec<&str> = line.split(',').collect();
    let number = |index: usize| -> i64 {
        fields[index]
            .parse()
            .unwrap_or_else(|_| panic!("Difficulty.csv field {index}: {line}"))
    };
    Difficulty {
        id: number(0) as i32,
        name: fields[1].trim_matches('"').to_owned(),
        instance_type: number(2) as usize,
        min_players: number(6) as i32,
        max_players: number(7) as i32,
        flags: number(8) as u32,
        toggle_id: number(10) as i32,
    }
}

fn difficulties() -> &'static [Difficulty] {
    static ROWS: OnceLock<Vec<Difficulty>> = OnceLock::new();
    ROWS.get_or_init(|| DIFFICULTY_CSV.lines().skip(1).map(parse_row).collect())
}

#[cfg(feature = "client-retail")]
pub(crate) fn saved_difficulty_name(id: i32) -> &'static str {
    difficulties()
        .iter()
        .find(|row| row.id == id)
        .map_or("", |row| row.name.as_str())
}

pub(crate) fn difficulty_argument(state: &mut LuaState) -> LuaResult<Option<&'static Difficulty>> {
    let id = f64::from_stack(state, 1)
        .map_err(|_| runtime_error("Usage: expected difficultyID number"))?;
    Ok(difficulties().iter().find(|row| f64::from(row.id) == id))
}

fn get_difficulty_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = difficulty_argument(state)? else {
        return Ok(0);
    };
    let flag = |bit: u32| Val::Bool(row.flags & bit != 0);
    let kind = INSTANCE_TYPES
        .get(row.instance_type)
        .copied()
        .unwrap_or("none");
    for text in [row.name.as_str(), kind] {
        let value = create_string(state, text);
        state.push(value);
    }
    let toggle = match row.toggle_id {
        0 => Val::Nil,
        id => Val::Num(f64::from(id)),
    };
    for value in [
        flag(HEROIC_STYLE_LOCKOUTS),
        Val::Bool(row.is_challenge_mode()),
        flag(DISPLAY_HEROIC),
        flag(DISPLAY_MYTHIC),
        toggle,
        Val::Bool(row.is_lfr()),
        Val::Num(f64::from(row.min_players)),
        Val::Num(f64::from(row.max_players)),
        flag(CAN_SELECT),
    ] {
        state.push(value);
    }
    Ok(11)
}

fn is_legacy_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let row = difficulty_argument(state)?;
    let value = row.map_or(Val::Nil, |row| Val::Bool(row.flags & LEGACY != 0));
    state.push(value);
    Ok(1)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetDifficultyInfo", get_difficulty_info)?;
    LuaApiMut::register_function(lua, "IsLegacyDifficulty", is_legacy_difficulty)
}
