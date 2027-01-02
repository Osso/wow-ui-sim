//! Persisted C_TTSSettings preferences, never public preference CVars.
//! Contract/evidence and unresolved native policies: docs/specs/c-factory-cf2-tts.md.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::saved_variables::SavedVariablesManager;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::{
    lua_api::methods::borrow_state_mut,
    lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static},
};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::c_tts_settings::LanguageProficiency;

mod preferences;

fn storage_manager(state: &LuaState) -> LuaResult<SavedVariablesManager> {
    let directory = borrow_state(state)?.cvars.model_storage_dir();
    Ok(SavedVariablesManager::with_storage_dir(directory))
}

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    // All 18 functions are declared on the other six pinned profiles, not Wrath.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let state = lua.state_mut();
    let namespace = register_namespace(state)?;
    preferences::register(state, namespace)
}

fn register_namespace(state: &mut LuaState) -> LuaResult<GcRef<Table>> {
    let namespace = super::ensure_namespace(state, "C_TTSSettings")?;
    // Forever and Retail TTSSettingsDocumentation.lua:207–220.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "ShouldOverrideMessage",
        should_override_message,
    )?;
    Ok(namespace)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTtsLanguageProficiency", supply_language_proficiency)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn embedded_language(message: &str) -> Option<i32> {
    message.match_indices("|L").find_map(|(start, marker)| {
        let tail = &message[start + marker.len()..];
        let (body, _) = tail.split_once("|l")?;
        let (id, _) = body.split_once('-')?;
        id.parse().ok()
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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
