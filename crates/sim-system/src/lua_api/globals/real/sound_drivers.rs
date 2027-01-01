//! Device catalogs exposed to the legacy sound settings functions.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
pub(crate) use sim_base::lua_api::globals::real::sound_drivers::SoundDrivers;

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
    ("Sound_GameSystem_RestartSoundSystem", restart_sound_system),
];

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLegacySoundDrivers", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let drivers: SoundDrivers = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid legacy sound drivers: {error}")))?;
    borrow_state_mut(state)?.legacy_sound_drivers = drivers;
    Ok(0)
}

/// The mixer reads its volumes at each sound, so a restart changes nothing here.
fn restart_sound_system(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

type DriverList = fn(&SoundDrivers) -> &[String];

fn push_count(state: &mut LuaState, list: DriverList) -> LuaResult<u32> {
    let count = list(&borrow_state(state)?.legacy_sound_drivers).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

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

fn game_output_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.game_output)
}
fn game_output_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.game_output)
}
fn game_input_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.game_input)
}
fn game_input_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.game_input)
}
fn chat_output_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.chat_output)
}
fn chat_output_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.chat_output)
}
fn chat_input_count(state: &mut LuaState) -> LuaResult<u32> {
    push_count(state, |drivers| &drivers.chat_input)
}
fn chat_input_name(state: &mut LuaState) -> LuaResult<u32> {
    push_name(state, |drivers| &drivers.chat_input)
}
