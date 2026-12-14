//! Device catalogs exposed to the legacy sound settings functions.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::create_string;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::{FromStack, TableBuilder};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use rilua::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SoundDrivers {
    game_output: Vec<String>,
    game_input: Vec<String>,
    chat_output: Vec<String>,
    chat_input: Vec<String>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
impl Default for SoundDrivers {
    fn default() -> Self {
        Self {
            game_output: vec!["Silent Output Device".into()],
            game_input: vec!["Silent Input Device".into()],
            chat_output: vec!["Silent Voice Output Device".into()],
            chat_input: vec!["Silent Voice Input Device".into()],
        }
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const QUERIES: &[(&str, RustFn)] = &[
    ("Sound_GameSystem_GetNumOutputDrivers", game_output_count),
    (
        "Sound_GameSystem_GetOutputDriverNameByIndex",
        game_output_name,
    ),
    ("Sound_GameSystem_GetNumInputDrivers", game_input_count),
    (
        "Sound_GameSystem_GetInputDriverNameByIndex",
        game_input_name,
    ),
    ("Sound_ChatSystem_GetNumOutputDrivers", chat_output_count),
    (
        "Sound_ChatSystem_GetOutputDriverNameByIndex",
        chat_output_name,
    ),
    ("Sound_ChatSystem_GetNumInputDrivers", chat_input_count),
    (
        "Sound_ChatSystem_GetInputDriverNameByIndex",
        chat_input_name,
    ),
];

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    register_legacy_sound_file_globals(lua)
}

/// Legacy file mute/restart globals for PTR, whose driver catalog stays
/// on the temporary Lua defaults (this module's `register_all` is
/// Retail/Forever-only). Publication matches the `C_Sound` queries.
pub(crate) fn register_ptr_sound_file_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Ptr {
        return Ok(());
    }
    register_legacy_sound_file_globals(lua)
}

/// Legacy file mute/restart globals. Publication is Retail/PTR/Forever;
/// other profiles keep the temporary Lua defaults.
fn register_legacy_sound_file_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "MuteSoundFile", mute_sound_file)?;
    LuaApiMut::register_function(lua, "UnmuteSoundFile", unmute_sound_file)?;
    LuaApiMut::register_function(
        lua,
        "Sound_GameSystem_RestartSoundSystem",
        restart_sound_system,
    )
}

/// Mute key: numeric fileDataIDs key the set; a path string is accepted
/// (VERIFIED legacy argument forms) without inventing a numeric ID.
fn read_file_key(state: &LuaState) -> LuaResult<MutedFileKey> {
    match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(value) if value.is_finite() && value >= 0.0 => Ok(MutedFileKey::Id(value as u32)),
        Val::Str(_) => Ok(MutedFileKey::Path),
        _ => Err(runtime_error("expected a fileDataID number or path string")),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum MutedFileKey {
    Id(u32),
    Path,
}

fn mute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_file_key(state)?;
    match key {
        MutedFileKey::Id(file_id) => {
            borrow_state_mut(state)?.muted_sound_files.insert(file_id);
        }
        MutedFileKey::Path => {}
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn unmute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_file_key(state)?;
    match key {
        MutedFileKey::Id(file_id) => {
            borrow_state_mut(state)?.muted_sound_files.remove(&file_id);
        }
        MutedFileKey::Path => {}
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn restart_sound_system(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLegacySoundDrivers", supply)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let drivers: SoundDrivers = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid legacy sound drivers: {error}")))?;
    borrow_state_mut(state)?.legacy_sound_drivers = drivers;
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
type DriverList = fn(&SoundDrivers) -> &[String];

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn push_count(state: &mut LuaState, list: DriverList) -> LuaResult<u32> {
    let count = list(&borrow_state(state)?.legacy_sound_drivers).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn push_name(state: &mut LuaState, list: DriverList) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let name = {
        let sim = borrow_state(state)?;
        usize::try_from(index)
            .ok()
            .and_then(|index| list(&sim.legacy_sound_drivers).get(index).cloned())
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn game_output_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.game_output)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn game_output_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.game_output)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn game_input_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.game_input)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn game_input_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.game_input)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn chat_output_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.chat_output)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn chat_output_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.chat_output)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn chat_input_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.chat_input)
}
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn chat_input_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.chat_input)
}
