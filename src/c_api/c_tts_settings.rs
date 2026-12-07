//! Persisted C_TTSSettings preferences, never public preference CVars.
//! Contract/evidence and unresolved native policies: docs/specs/c-factory-cf2-tts.md.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use crate::saved_variables::SavedVariablesManager;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::{
    lua_api::methods::borrow_state_mut,
    lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static},
};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn storage_manager(state: &LuaState) -> LuaResult<SavedVariablesManager> {
    let directory = borrow_state(state)?.cvars.model_storage_dir();
    Ok(SavedVariablesManager::with_storage_dir(directory))
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    // All 18 functions are declared on the other six pinned profiles, not Wrath.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    register_namespace(lua.state_mut())?;
    let manager = storage_manager(lua.state_mut())?;
    let saved = manager.load_model(lua.state_mut(), "TTSSettings")?;
    super::set_global_val(lua.state_mut(), "__tts_saved_value", saved);
    LuaApiMut::register_function(lua, "__tts_persist", persist_preferences)?;
    lua.exec_bytes(
        include_bytes!("c_tts_settings.lua"),
        "@src/c_api/c_tts_settings.lua",
    )?;
    Ok(())
}

fn register_namespace(state: &mut LuaState) -> LuaResult<()> {
    let _namespace = super::ensure_namespace(state, "C_TTSSettings")?;
    // Forever and Retail TTSSettingsDocumentation.lua:207–220.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        _namespace,
        "ShouldOverrideMessage",
        should_override_message,
    )?;
    Ok(())
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTtsLanguageProficiency", supply_language_proficiency)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[derive(Debug)]
pub(crate) struct LanguageProficiency {
    required: u32,
    player: Option<u32>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn should_override_message(state: &mut LuaState) -> LuaResult<u32> {
    let language = i32::from_stack(state, 1)?;
    let message = String::from_stack(state, 2)?;
    let effective_language = match language {
        // R88h196: Forever 70707 takes the language from a |L marker.
        297 => embedded_language(&message).unwrap_or_default(),
        language => language,
    };
    let replace = {
        let sim = borrow_state(state)?;
        should_replace_for_language(&sim, effective_language)
    };
    state.push(Val::Bool(replace));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn embedded_language(message: &str) -> Option<i32> {
    message.match_indices("|L").find_map(|(start, marker)| {
        let tail = &message[start + marker.len()..];
        let (body, _) = tail.split_once("|l")?;
        let (id, _) = body.split_once('-')?;
        id.parse().ok()
    })
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn should_replace_for_language(sim: &crate::lua_api::state::SimState, language: i32) -> bool {
    if language == 0 {
        return false;
    }
    // R88h196: without a player, the native comparison is 0 < 300.
    if !sim.player.present {
        return true;
    }
    sim.tts_language_proficiency
        .get(&language)
        .is_some_and(|values| values.player.unwrap_or_default() < values.required)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_language_proficiency(state: &mut LuaState) -> LuaResult<u32> {
    let language = i32::from_stack(state, 1)?;
    let values = LanguageProficiency {
        required: u32::from_stack(state, 2)?,
        player: Option::from_stack(state, 3)?,
    };
    borrow_state_mut(state)?
        .tts_language_proficiency
        .insert(language, values);
    Ok(0)
}

fn persist_preferences(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    if !matches!(value, Val::Table(_)) {
        return Err(rilua::runtime_error(
            "TTS persistence requires a preference table",
        ));
    }
    storage_manager(state)?
        .save_model(state, "TTSSettings", value)
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    Ok(0)
}
