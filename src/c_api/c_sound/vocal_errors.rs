//! Retail 70783 VocalUISounds base catalog (R88h135).

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::HashMap;
use std::sync::LazyLock;

#[cfg(not(feature = "client-ptr"))]
const DATA: &str = include_str!("../../../data/db2/retail-12.1.5.70783/VocalUISounds.csv");
#[cfg(feature = "client-ptr")]
const DATA: &str = include_str!("../../../data/db2/ptr-12.1.7.70493/VocalUISounds.csv");
const ANY_CLASS: u32 = 0;
const MALE_UNIT_SEX: i32 = 2;
const FEMALE_UNIT_SEX: i32 = 3;
const SPEECH_GATES: [&str; 3] = [
    "Sound_EnableAllSound",
    "Sound_EnableDialog",
    "Sound_EnableErrorSpeech",
];
type VoiceKey = (u32, u32, u32);
static CATALOG: LazyLock<HashMap<VoiceKey, [u32; 2]>> = LazyLock::new(load_catalog);

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    crate::c_api::register_namespace_function_from_r88y(
        state,
        "C_Sound",
        "PlayVocalErrorSound",
        play_error,
    )
}

fn load_catalog() -> HashMap<VoiceKey, [u32; 2]> {
    DATA.lines().skip(1).map(parse_vocal_row).collect()
}

fn parse_vocal_row(row: &str) -> (VoiceKey, [u32; 2]) {
    let mut fields = row
        .split(',')
        .skip(1)
        .map(|field| field.parse().expect("invalid VocalUISounds catalog field"));
    let [voice, race, class, first, second] =
        std::array::from_fn(|_| fields.next().expect("missing VocalUISounds catalog field"));
    ((voice, race, class), [first, second])
}

fn play_error(state: &mut LuaState) -> LuaResult<u32> {
    let voice = u32::from_stack(state, 1)?;
    let kit = {
        let sim = borrow_state(state)?;
        let speech_enabled = SPEECH_GATES.iter().all(|name| sim.cvars.get_bool(name));
        if !speech_enabled {
            return Ok(0);
        }
        let player = &sim.player;
        let race = player
            .race_index
            .checked_add(1)
            .and_then(|id| u32::try_from(id).ok());
        race.and_then(|id| pick_kit(voice, id, player.class_index as u32, player.sex))
    };
    match kit {
        Some(kit) => super::request_sound_kit(state, kit),
        None => Ok(0),
    }
}

// INFERRED: an exact class row wins; class zero represents a generic row.
// Male/female use the first/second catalog columns. No other race is borrowed.
fn pick_kit(voice: u32, race: u32, class: u32, sex: i32) -> Option<u32> {
    let column = match sex {
        MALE_UNIT_SEX => 0,
        FEMALE_UNIT_SEX => 1,
        _ => return None,
    };
    let rows = CATALOG
        .get(&(voice, race, class))
        .or_else(|| CATALOG.get(&(voice, race, ANY_CLASS)))?;
    let kit = rows[column];
    (kit != 0).then_some(kit)
}
