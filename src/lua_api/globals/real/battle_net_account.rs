//! INFERRED local Battle.net account identity from supplied simulator state.

use crate::c_api::c_battle_net::Presence;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    table_set_rust_fn_static(state, state.global, "BNGetInfo", get_info)
}

#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let (info, eligible) = {
        let sim = borrow_state(state)?;
        (
            sim.player_bnet_info.clone(),
            sim.bnet_connection.features_enabled && sim.player_bnet_account_present,
        )
    };
    if !eligible {
        return Ok(0);
    }
    let battle_tag = info
        .battle_tag
        .as_deref()
        .map_or(Val::Nil, |value| create_string(state, value));
    state.push(Val::Nil);
    state.push(battle_tag);
    state.push(Val::Num(info.account_id as f64));
    push_broadcast_and_presence(state)?;
    state.push(Val::Bool(info.is_real_id_enabled));
    state.push(Val::Bool(info.is_appear_offline));
    Ok(8)
}

/// Mists, Era and Anniversary have no BattleTag: it is empty. The ID is the supplied local
/// account of the legacy friend globals, else 0.
#[cfg(classic_client_api)]
fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let account_id = borrow_state(state)?.legacy_bnet.local_account_id;
    let battle_tag = create_string(state, "");
    state.push(Val::Nil);
    state.push(battle_tag);
    state.push(Val::Num(f64::from(account_id.unwrap_or(0))));
    push_broadcast_and_presence(state)?;
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    Ok(8)
}

/// Wrath reads `presenceID, toonID, broadcast, AFK, DND` (`FriendsFrame.lua:2346`,
/// `BNet.lua:297`). The presence ID is the supplied local account. No local toon is modeled.
#[cfg(feature = "client-wrath")]
fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let account_id = borrow_state(state)?.legacy_bnet.local_account_id;
    state.push(account_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    state.push(Val::Nil);
    push_broadcast_and_presence(state)?;
    Ok(5)
}

/// The broadcast text, AFK and DND.
fn push_broadcast_and_presence(state: &mut LuaState) -> LuaResult<()> {
    let (broadcast, is_afk, is_dnd) = {
        let sim = borrow_state(state)?;
        (
            sim.bnet_custom_message.clone(),
            sim.bnet_presence == Presence::Afk,
            sim.bnet_presence == Presence::Dnd,
        )
    };
    let broadcast = create_string(state, &broadcast);
    state.push(broadcast);
    state.push(Val::Bool(is_afk));
    state.push(Val::Bool(is_dnd));
    Ok(())
}
