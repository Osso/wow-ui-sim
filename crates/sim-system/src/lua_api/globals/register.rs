use super::super::env::WowLuaAppData;
use super::super::hot_literals::HotLiteralRegistry;
use crate::lua_api::methods::borrow_state;
use rilua::LuaApiMut;

/// Pre-intern the Track 1 whitelist via `intern_string_static` and stash
/// the resulting [`HotLiteralHandles`] on the Lua app-data so later
/// consumers can fetch an already-interned handle without re-hashing.
/// Must run at the top of the bootstrap pass, before any other registrar
/// touches the string arena.
pub fn prewarm_hot_literal_registry(lua: &mut rilua::Lua) {
    let handles = HotLiteralRegistry::install(lua.state_mut());
    let app_data = lua
        .state_mut()
        .app_data_mut::<WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app_data.hot_literals = Some(handles);
}

pub fn register_bootstrap_time_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetTime", get_time)?;
    LuaApiMut::register_function(lua, "GetTimePreciseSec", get_time)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "GetSessionTime", get_time)?;
    LuaApiMut::register_function(lua, "GetServerTime", get_server_time)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "GetRaidDifficultyID", get_raid_difficulty_id)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(
        lua,
        "GetLegacyRaidDifficultyID",
        get_legacy_raid_difficulty_id,
    )?;
    LuaApiMut::register_function(lua, "GetTickTime", get_tick_time)?;
    Ok(())
}

pub fn register_lfd_deserter(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Wrath
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::real::lfd_deserter::register(lua)?;
    }
    Ok(())
}

pub fn update_ui_parent_position(_state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    Ok(0)
}

fn get_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let elapsed = {
        let sim = borrow_state(state)?;
        sim.clock_elapsed().as_secs_f64()
    };
    state.push(rilua::Val::Num(elapsed));
    Ok(1)
}

fn get_server_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(crate::server_time::server_time_seconds()));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_raid_difficulty_id(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let difficulty_id = {
        let sim = borrow_state(state)?;
        let selected = sim.world.selected_raid_difficulty;
        match selected.unwrap_or(sim.world.instance_difficulty) {
            id if id > 0 => id,
            _ => 14,
        }
    };
    state.push(rilua::Val::Num(f64::from(difficulty_id)));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_legacy_raid_difficulty_id(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let id = borrow_state(state)?
        .world
        .selected_legacy_raid_difficulty
        .unwrap_or(3);
    state.push(rilua::Val::Num(f64::from(id)));
    Ok(1)
}

fn get_tick_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(1.0 / 60.0));
    Ok(1)
}
