//! Retail/Forever client identity and expansion globals.
//!
//! Values come from the pinned client profile, generated global strings, and
//! loaded Blizzard constants. Native value parity is INFERRED R88g9 unless a
//! source comment states otherwise.

use crate::client_profile::{
    ACTIVE, CLIENT_DISPLAY_EXPANSION_LEVEL, ClientProfile, SIMULATOR_LOCALE,
};
use crate::lua_api::methods::{create_string, table_get};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_expansion_queries(lua)?;
    // Retail and Forever ExpansionDocumentation.lua:10.
    LuaApiMut::register_function(lua, "CanUpgradeToCurrentExpansion", can_upgrade_expansion)?;
    LuaApiMut::register_function(lua, "GetLocale", get_locale)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(
        lua,
        "DoesCurrentLocaleSellExpansionLevels",
        does_locale_sell_expansion_levels,
    )?;
    LuaApiMut::register_function(
        lua,
        "IsCharacterTimerunning",
        super::glue_character_season::is_character_timerunning,
    )?;
    LuaApiMut::register_function(lua, "IsMacClient", is_mac_client)?;
    LuaApiMut::register_function(lua, "IsWindowsClient", is_windows_client)?;
    LuaApiMut::register_function(lua, "Is64BitClient", is_64_bit_client)?;
    LuaApiMut::register_function(lua, "IsDemonHunterAvailable", is_demon_hunter_available)?;
    super::global_observations::register_all(lua)?;
    super::unit_observations::register_all(lua)?;
    super::unit_power_bars::register_all(lua)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_expansion_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetExpansionLevel", get_expansion_level)?;
    #[cfg(feature = "retail-12-1-5")]
    LuaApiMut::register_function(lua, "GetServerExpansionLevel", get_server_expansion_level)?;
    #[cfg(feature = "client-wowforever")]
    LuaApiMut::register_function(lua, "GetMaximumExpansionLevel", get_maximum_expansion_level)?;
    LuaApiMut::register_function(
        lua,
        "GetClientDisplayExpansionLevel",
        get_client_display_expansion_level,
    )?;
    LuaApiMut::register_function(lua, "GetAccountExpansionLevel", get_account_expansion_level)?;
    LuaApiMut::register_function(lua, "GetMaxPlayerLevel", get_max_player_level)?;
    LuaApiMut::register_function(
        lua,
        "GetMaxLevelForExpansionLevel",
        get_max_level_for_expansion_level,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetMaxLevelForPlayerExpansion",
        get_max_level_for_player_expansion,
    )?;
    LuaApiMut::register_function(lua, "GetExpansionForLevel", get_expansion_for_level)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_expansion_for_level(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: select the smallest known cap covering the level; ties prefer newer expansions.
    let level = i32::from_stack(state, 1)?;
    let result = crate::client_profile::EXPANSION_LEVEL_CAPS
        .iter()
        .filter(|(_, cap)| level > 0 && level <= *cap)
        .min_by_key(|(expansion, cap)| (*cap, -*expansion));
    if let Some((expansion, _)) = result {
        state.push(Val::Num(f64::from(*expansion)));
        Ok(1)
    } else {
        Ok(0)
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    let expansion = crate::lua_api::methods::borrow_state(state)?.player_expansion_level;
    state.push(Val::Num(f64::from(expansion)));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn get_server_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the default server runs the pinned Retail expansion, regardless of ownership.
    state.push(Val::Num(f64::from(ACTIVE.current_expansion_level())));
    Ok(1)
}

/// Forever: zero at client start; a server can raise it (clean-room request 139).
#[cfg(feature = "client-wowforever")]
fn get_maximum_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(ACTIVE.current_expansion_level())));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_client_display_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(CLIENT_DISPLAY_EXPANSION_LEVEL)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_account_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = account_expansion_level(state)?;
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn account_expansion_level(state: &LuaState) -> LuaResult<i32> {
    // Simulator choice: unless supplied, the logged-in account owns the highest
    // expansion of the client, whatever level the client shows.
    let account_level = crate::lua_api::methods::borrow_state(state)?.account_expansion_level;
    Ok(account_level.unwrap_or(ACTIVE.current_expansion_level()))
}

#[cfg(modern_retail_api)]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetAccountExpansionLevel", supply_account_expansion_level)
}

/// `A_Admin.SetAccountExpansionLevel([level])`: nil restores the highest expansion.
/// `UPDATE_EXPANSION_LEVEL` carries the new and the old levels (clean-room answer 566); its
/// last value tells an upgrade from an expansion trial.
#[cfg(modern_retail_api)]
fn supply_account_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = Option::<i32>::from_stack(state, 1)?;
    let previous = account_expansion_level(state)?;
    let player_level = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        sim.account_expansion_level = level;
        sim.player_expansion_level
    };
    let owned = account_expansion_level(state)?;
    let [player_level, owned, previous] =
        [player_level, owned, previous].map(|level| Val::Num(f64::from(level)));
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UPDATE_EXPANSION_LEVEL",
        &[
            player_level,
            owned,
            player_level,
            previous,
            Val::Bool(false),
        ],
    )?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_upgrade_expansion(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: compare ownership with the current expansion. Native offer gates are unknown.
    let can_upgrade = account_expansion_level(state)? < ACTIVE.current_expansion_level();
    state.push(Val::Bool(can_upgrade));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_max_player_level(state: &mut LuaState) -> LuaResult<u32> {
    let max_level = global_max_player_level(state);
    state.push(Val::Num(max_level));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_max_level_for_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    let expansion_level = i32::from_stack(state, 1)?;
    let max_level = max_level_for_expansion(state, expansion_level);
    state.push(Val::Num(max_level));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_max_level_for_player_expansion(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the player plays the expansion that the client runs. Forever can
    // override this to 70 for a runtime object of unknown meaning; not modelled.
    let max_level = max_level_for_expansion(state, ACTIVE.current_expansion_level());
    state.push(Val::Num(max_level));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn does_locale_sell_expansion_levels(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (clean-room answer 508): false for the regions CN, TW and KR only.
    let sells = !["CN", "TW", "KR"]
        .iter()
        .any(|region| SIMULATOR_LOCALE.ends_with(region));
    state.push(Val::Bool(sells));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_locale(state: &mut LuaState) -> LuaResult<u32> {
    let locale = create_string(state, SIMULATOR_LOCALE);
    state.push(locale);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_mac_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(cfg!(target_os = "macos")));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_windows_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(cfg!(target_os = "windows")));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_64_bit_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(cfg!(target_pointer_width = "64")));
    Ok(1)
}

/// INFERRED (clean-room answer 512): a constant of the client.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_demon_hunter_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn core_max_player_level() -> f64 {
    crate::lua_api::globals::strings::string_data::GAME_INT_CONSTANTS
        .iter()
        .find(|(name, _)| *name == "MAX_PLAYER_LEVEL")
        .map_or(0.0, |(_, value)| f64::from(*value))
}

fn global_max_player_level(state: &mut LuaState) -> f64 {
    let value = table_get(state, Val::Table(state.global), "MAX_PLAYER_LEVEL");
    numeric_level(value)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn max_level_for_expansion(state: &mut LuaState, expansion_level: i32) -> f64 {
    let levels = table_get(state, Val::Table(state.global), "MAX_PLAYER_LEVEL_TABLE");
    let Val::Table(levels) = levels else {
        return pinned_expansion_level_cap(expansion_level)
            .unwrap_or_else(|| global_max_player_level(state));
    };
    let level = state
        .gc
        .tables
        .get(levels)
        .and_then(|table| Some(table.get_int(i64::from(expansion_level))))
        .filter(|value| matches!(value, Val::Num(_)));
    level.map_or_else(
        || {
            pinned_expansion_level_cap(expansion_level)
                .unwrap_or_else(|| global_max_player_level(state))
        },
        numeric_level,
    )
}

fn pinned_expansion_level_cap(expansion_level: i32) -> Option<f64> {
    let cap = crate::client_profile::EXPANSION_LEVEL_CAPS
        .iter()
        .find(|(level, _)| *level == expansion_level)
        .map(|(_, cap)| f64::from(*cap));
    // Forever has no level outside its table; other clients use the global cap.
    if ACTIVE == ClientProfile::WowForever {
        Some(cap.unwrap_or(0.0))
    } else {
        cap
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn numeric_level(value: Val) -> f64 {
    match value {
        Val::Num(number) => number,
        _ => core_max_player_level(),
    }
}
