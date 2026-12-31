//! Sound-kit requests share one model across C_Sound and the legacy global.

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
mod options;
#[cfg(not(feature = "client-wrath"))]
mod playback;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod vocal_errors;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub use options::PlaySoundRequest;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) use playback::HeadlessPlayback;

use super::helpers::ensure_namespace;
use crate::c_api::item_location::read_numeric_item_slot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Sound")?;
    table_set_rust_fn_static(state, namespace, "PlaySound", play_sound)?;
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(state, namespace, "PlayItemSound", play_item_sound)?;
    }
    #[cfg(any(feature = "client-wowforever", classic_client_api))]
    super::helpers::register_namespace_function_with_flags(
        state,
        "C_Sound",
        "PlayVocalErrorSound",
        play_supplied_vocal_error,
        3,
    )?;
    #[cfg(not(feature = "client-wrath"))]
    playback::register(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    options::register(state)?;
    Ok(())
}

/// The number of sound entries of a kit. The simulator knows one file for each of its kits; every
/// other kit counts as unknown and has 0 entries.
pub(crate) fn get_sound_entry_count(state: &mut LuaState) -> LuaResult<u32> {
    let kit = usage_integer(state, "Usage: GetSoundEntryCount(soundKitID)")?;
    let known =
        u32::try_from(kit).is_ok_and(|kit| crate::sound::SUPPORTED_SOUND_KITS.contains(&kit));
    state.push(Val::Num(f64::from(u8::from(known))));
    Ok(1)
}

pub(crate) fn play_sound(state: &mut LuaState) -> LuaResult<u32> {
    let sound_kit_id = u32::from_stack(state, 1)?;
    request_sound_kit(state, sound_kit_id)
}

// Enum.ItemSoundType.Close is the last accepted selector (R88h195, Retail 70688).
const ITEM_SOUND_TYPE_CLOSE: u32 = 3;

// Retail and Forever SoundDocumentation.lua:41; R88h195 verifies that
// Pickup, Drop, Use and Close resolve their own ordinary kit slots.
fn play_item_sound(state: &mut LuaState) -> LuaResult<u32> {
    let sound_type = u32::from_stack(state, 1)?;
    if sound_type > ITEM_SOUND_TYPE_CLOSE {
        return Ok(0);
    }
    let location = stack_val(state, 2);
    let Some(slot) = read_numeric_item_slot(state, location) else {
        return Ok(0);
    };
    let kit = {
        let sim = borrow_state(state)?;
        slot.item_id(&sim)
            .and_then(|item_id| sim.item_sound_kits.get(&(item_id, sound_type)).copied())
    };
    if let Some(kit) = kit {
        request_sound_kit(state, kit)?;
    }
    Ok(0)
}

#[cfg(feature = "client-wrath")]
pub(crate) fn request_named_sound(
    state: &mut LuaState,
    name: Vec<u8>,
    sound_kit_id: Option<u32>,
) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.last_sound_name_requested = Some(name);
        sim.last_sound_kit_requested = None;
    }
    match sound_kit_id {
        Some(kit) => request_sound_kit(state, kit),
        None => Ok(0),
    }
}

pub(crate) fn request_sound_kit(state: &mut LuaState, sound_kit_id: u32) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_kit_requested = Some(sound_kit_id);
    if let Some(manager) = sim.sound_manager.as_mut() {
        let _ = manager.play_sound(sound_kit_id);
    }
    Ok(0)
}

// INFERRED from the original error consumer and the existing simulator sound gates.
// INFERRED R88h221: select recovered race/sex rows; native speech gates UNKNOWN.
// The Classic clients have only the supplied kits: their VocalUISounds rows are not extracted.
#[cfg(any(feature = "client-wowforever", classic_client_api))]
fn play_supplied_vocal_error(state: &mut LuaState) -> LuaResult<u32> {
    let voice = u32::from_stack(state, 1)?;
    let kit = {
        let sim = borrow_state(state)?;
        let enabled = [
            "Sound_EnableAllSound",
            "Sound_EnableDialog",
            "Sound_EnableErrorSpeech",
        ]
        .iter()
        .all(|name| sim.cvars.get_bool(name));
        if !enabled {
            return Ok(0);
        }
        let supplied = sim.vocal_error_sound_kits.get(&voice).copied();
        #[cfg(feature = "client-wowforever")]
        let supplied = supplied
            .or_else(|| forever_vocal_kit(voice, sim.player.race_index + 1, sim.player.sex));
        supplied
    };
    match kit {
        Some(kit) => request_sound_kit(state, kit),
        None => Ok(0),
    }
}

#[cfg(feature = "client-wowforever")]
fn forever_vocal_kit(voice: u32, race: usize, sex: i32) -> Option<u32> {
    let column = match sex {
        2 => 4,
        3 => 5,
        _ => return None,
    };
    let data = include_str!("../../data/db2/wowforever-1.60.1.70707/VocalUISounds.tsv");
    for row in data.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields[1].parse::<u32>().ok() == Some(voice)
            && fields[2].parse::<usize>().ok() == Some(race)
        {
            let kit = fields[column]
                .parse::<u32>()
                .expect("valid vocal sound kit");
            return (kit != 0).then_some(kit);
        }
    }
    None
}
