//! `C_PlayerInfo.UnitIsSameServer(playerLocation)` and the global `UnitIsSameServer(unit)`.
//! Mists, Era and Anniversary `PlayerLocationDocumentation.lua:97`; Retail and Forever too.

use super::player_location::player_location_guid;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The server part of the GUIDs that the roster model makes. It names no realm.
const GENERATED_SERVER: u32 = 0;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PlayerInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "UnitIsSameServer",
        location_is_same_server,
    )?;
    table_set_rust_fn_static(state, state.global, "UnitIsSameServer", unit_is_same_server)
}

fn location_is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let guid = player_location_guid(state)?;
    push_same_server(state, guid)
}

/// `UnitPopupSharedButtonMixins.lua:2272` passes one unit.
fn unit_is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let guid = existing_guid_for_unit(&*borrow_state(state)?, &unit);
    push_same_server(state, guid)
}

fn push_same_server(state: &mut LuaState, guid: Option<String>) -> LuaResult<u32> {
    let local = existing_guid_for_unit(&*borrow_state(state)?, "player");
    let local = local.as_deref().and_then(server_id);
    let remote = guid.as_deref().and_then(server_id);
    // A made roster member is on the realm of the player, as `UnitRealmRelationship` says.
    let same = local.is_some() && (remote == local || remote == Some(GENERATED_SERVER));
    state.push(Val::Bool(same));
    Ok(1)
}

pub(super) fn server_id(guid: &str) -> Option<u32> {
    let mut fields = guid.split('-');
    if fields.next()? != "Player" {
        return None;
    }
    fields.next()?.parse().ok()
}
