//! Forever host observations for account locale and voice-provider consumers.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, val_to_string,
};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let account = super::helpers::ensure_namespace(state, "C_AccountServices")?;
    table_set_rust_fn_static(state, account, "GetPreferredLocales", preferred_locales)?;
    let voice = super::helpers::ensure_namespace(state, "C_VoiceChat")?;
    // Forever VoiceChatDocumentation.lua:116.
    table_set_rust_fn_static(
        state,
        voice,
        "GetActiveVoiceProviderID",
        active_voice_provider,
    )?;
    table_set_rust_fn_static(state, voice, "SetActiveVoiceProvider", select_provider)?;
    table_set_rust_fn_static(state, voice, "RestoreActiveVoiceProvider", restore_provider)?;
    let discord = super::helpers::ensure_namespace(state, "C_Discord")?;
    // Forever DiscordDocumentation.lua:197.
    table_set_rust_fn_static(state, discord, "IsVoiceEnabled", discord_voice_enabled)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPreferredLocales", set_preferred_locales)?
        .set_function("SetActiveVoiceProviderID", set_active_voice_provider)?
        .set_function("SetVoiceProviderPreferences", supply_provider_preferences)?
        .set_function("SetDiscordVoiceEnabled", set_discord_voice_enabled)
}

fn preferred_locales(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?
        .forever_startup
        .preferred_locales
        .clone();
    let ids = create_table(state);
    let names = create_table(state);
    for (index, (id, name)) in rows.into_iter().enumerate() {
        let name = create_string(state, &name);
        super::helpers::set_table_array(state, ids, index as i64 + 1, Val::Num(f64::from(id)));
        super::helpers::set_table_array(state, names, index as i64 + 1, name);
    }
    state.push(ids);
    state.push(names);
    Ok(2)
}

fn set_preferred_locales(state: &mut LuaState) -> LuaResult<u32> {
    let arguments = &state.stack[state.base..state.top];
    if !arguments.len().is_multiple_of(2) {
        return Err(runtime_error(
            "A_Admin.SetPreferredLocales: expected ID/name pairs",
        ));
    }
    let mut rows = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for pair in arguments.chunks_exact(2) {
        let row = read_locale(state, pair[0], pair[1])?;
        if !seen.insert(row.0) {
            return Err(runtime_error(
                "A_Admin.SetPreferredLocales: duplicate locale ID",
            ));
        }
        rows.push(row);
    }
    borrow_state_mut(state)?.forever_startup.preferred_locales = rows;
    Ok(0)
}

fn read_locale(state: &LuaState, id: Val, name: Val) -> LuaResult<(i32, String)> {
    const ERROR: &str =
        "A_Admin.SetPreferredLocales: expected positive integral ID and nonempty name";
    let id = super::helpers::validate_supplied_relation_id(id, ERROR)?
        .filter(|id| *id > 0)
        .ok_or_else(|| runtime_error(ERROR))?;
    let Val::Str(_) = name else {
        return Err(runtime_error(ERROR));
    };
    let name = val_to_string(state, name)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| runtime_error(ERROR))?;
    Ok((id, name))
}

fn active_voice_provider(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .forever_startup
        .active_voice_provider_id;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn set_active_voice_provider(state: &mut LuaState) -> LuaResult<u32> {
    // Forever VoiceProviderID enum: Legacy = 0, Discord = 1.
    let id = match stack_val(state, 1) {
        Val::Num(0.0) => 0,
        Val::Num(1.0) => 1,
        _ => {
            return Err(runtime_error(
                "A_Admin.SetActiveVoiceProviderID: expected Legacy or Discord",
            ));
        }
    };
    borrow_state_mut(state)?
        .forever_startup
        .active_voice_provider_id = id;
    Ok(0)
}

fn discord_voice_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.forever_startup.discord_voice_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_discord_voice_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(runtime_error(
            "A_Admin.SetDiscordVoiceEnabled: expected boolean",
        ));
    };
    borrow_state_mut(state)?
        .forever_startup
        .discord_voice_enabled = enabled;
    Ok(0)
}

// VoiceChatDocumentation.lua:1483–1484.
fn provider_id(state: &LuaState, index: i32) -> LuaResult<u8> {
    match stack_val(state, index) {
        Val::Num(0.0) => Ok(0),
        Val::Num(1.0) => Ok(1),
        _ => Err(runtime_error("expected Legacy or Discord voice provider")),
    }
}

fn supply_provider_preferences(state: &mut LuaState) -> LuaResult<u32> {
    let preferred = provider_id(state, 1)?;
    let party = if matches!(stack_val(state, 2), Val::Nil) {
        None
    } else {
        Some(provider_id(state, 2)?)
    };
    let mut sim = borrow_state_mut(state)?;
    sim.forever_startup.preferred_voice_provider_id = preferred;
    sim.forever_startup.party_voice_provider_id = party;
    Ok(0)
}

fn select_provider(state: &mut LuaState) -> LuaResult<u32> {
    let id = provider_id(state, 1)?;
    change_provider(state, id)?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn restore_provider(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let sim = borrow_state(state)?;
        let preferences = &sim.forever_startup;
        preferences
            .party_voice_provider_id
            .unwrap_or(preferences.preferred_voice_provider_id)
    };
    let changed = change_provider(state, id)?;
    state.push(Val::Bool(changed));
    Ok(1)
}

fn change_provider(state: &mut LuaState, id: u8) -> LuaResult<bool> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let provider = &mut sim.forever_startup.active_voice_provider_id;
        let changed = *provider != id;
        *provider = id;
        changed
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "VOICE_CHAT_ACTIVE_VOICE_PROVIDER_CHANGED",
            &[Val::Num(f64::from(id))],
        )?;
    }
    Ok(changed)
}
