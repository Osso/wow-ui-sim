//! `C_PlayerInfo.UnitIsSameServer(playerLocation)` and the global `UnitIsSameServer`.
//! Mists, Era and Anniversary `PlayerLocationDocumentation.lua:97`; Retail and Forever too.

#[cfg(not(feature = "client-wrath"))]
use super::player_location::player_location_guid;
#[cfg(not(feature = "client-wrath"))]
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The server part of the GUIDs that the roster model makes. It names no realm.
const GENERATED_SERVER: u32 = 0;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    register_location_query(state)?;
    table_set_rust_fn_static(state, state.global, "UnitIsSameServer", unit_is_same_server)
}

#[cfg(not(feature = "client-wrath"))]
fn register_location_query(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PlayerInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "UnitIsSameServer",
        location_is_same_server,
    )
}

#[cfg(not(feature = "client-wrath"))]
fn location_is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let guid = player_location_guid(state)?;
    push_same_server(state, "player", guid)
}

/// `UnitPopupSharedButtonMixins.lua:2272` passes one unit. Wrath passes two
/// (`FriendsFrame.lua:1304`, `UnitPopup.lua:1172`).
fn unit_is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let first = String::from_stack(state, 1)?;
    let (local, unit) = if ACTIVE == ClientProfile::Wrath {
        (first, String::from_stack(state, 2)?)
    } else {
        ("player".to_owned(), first)
    };
    let guid = existing_guid_for_unit(&*borrow_state(state)?, &unit);
    push_same_server(state, &local, guid)
}

fn push_same_server(
    state: &mut LuaState,
    local_unit: &str,
    guid: Option<String>,
) -> LuaResult<u32> {
    let local = existing_guid_for_unit(&*borrow_state(state)?, local_unit);
    let local = local.as_deref().and_then(server_id);
    let remote = guid.as_deref().and_then(server_id);
    state.push(Val::Bool(is_same_server(local, remote)));
    Ok(1)
}

/// A made roster member is on the realm of the player, as `UnitRealmRelationship` says.
fn is_same_server(first: Option<u32>, second: Option<u32>) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    first == second || first == GENERATED_SERVER || second == GENERATED_SERVER
}

pub(super) fn server_id(guid: &str) -> Option<u32> {
    let mut fields = guid.split('-');
    if fields.next()? != "Player" {
        return None;
    }
    fields.next()?.parse().ok()
}
