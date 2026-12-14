//! Sound-kit requests share one model across C_Sound and the legacy global.

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
mod options;
#[cfg(feature = "client-retail")]
pub(crate) mod vocal_errors;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub use options::PlaySoundRequest;

use super::helpers::ensure_namespace;
use crate::c_api::item_location::read_numeric_item_slot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Sound")?;
    table_set_rust_fn_static(state, namespace, "PlaySound", play_sound)?;
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        // Retail/PTR/Forever SoundDocumentation.lua declares both queries.
        table_set_rust_fn_static(state, namespace, "GetSoundScaledVolume", scaled_volume)?;
        table_set_rust_fn_static(state, namespace, "IsPlaying", is_playing)?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(state, namespace, "PlayItemSound", play_item_sound)?;
    }
    #[cfg(feature = "client-wowforever")]
    super::helpers::register_namespace_function_with_flags(
        state,
        "C_Sound",
        "PlayVocalErrorSound",
        play_supplied_vocal_error,
        3,
    )?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    options::register(state)?;
    Ok(())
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

fn request_sound_kit(state: &mut LuaState, sound_kit_id: u32) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_kit_requested = Some(sound_kit_id);
    if let Some(manager) = sim.sound_manager.as_mut() {
        let _ = manager.play_sound(sound_kit_id);
    }
    Ok(0)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn read_handle(state: &LuaState, api: &str) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1)).map_err(|_| {
        rilua::runtime_error(format!(
            "{api}. Secret values are only allowed during untainted execution for this argument."
        ))
    })?;
    match value {
        Val::Num(value) if value.is_finite() && value >= 0.0 => Ok(value as u32),
        _ => Err(rilua::runtime_error(format!(
            "{api} expects a numeric sound handle"
        ))),
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn scaled_volume(state: &mut LuaState) -> LuaResult<u32> {
    let handle = read_handle(state, "C_Sound.GetSoundScaledVolume")?;
    let volume = borrow_state(state)?
        .sound_handles
        .get(&handle)
        .map_or(0.0, |(volume, _)| *volume);
    state.push(Val::Num(volume));
    Ok(1)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn is_playing(state: &mut LuaState) -> LuaResult<u32> {
    let handle = read_handle(state, "C_Sound.IsPlaying")?;
    let playing = borrow_state(state)?
        .sound_handles
        .get(&handle)
        .is_some_and(|(_, playing)| *playing);
    state.push(Val::Bool(playing));
    Ok(1)
}

// INFERRED from the original error consumer and the existing simulator sound gates.
// INFERRED R88h221: select recovered race/sex rows; native speech gates UNKNOWN.
#[cfg(feature = "client-wowforever")]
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
        sim.vocal_error_sound_kits
            .get(&voice)
            .copied()
            .or_else(|| forever_vocal_kit(voice, sim.player.race_index + 1, sim.player.sex))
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
