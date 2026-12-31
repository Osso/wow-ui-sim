//! BattleTag invites that start from a character, on every client but Wrath: a check remembers
//! the character, then the confirmation sends the request.
//! No Battle.net server is contacted. INFERRED: each call records its local request.

use super::requests::record_invite;
use crate::lua_api::globals::group_queries::unit_name_for;
#[cfg(classic_client_api)]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_probes::resolve_unit_is_player;
#[cfg(classic_client_api)]
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&'static str, rilua::RustFn)] = &[
        ("BNCheckBattleTagInviteToUnit", check_unit),
        ("BNCheckBattleTagInviteToGuildMember", check_guild_member),
        #[cfg(classic_client_api)]
        ("BNSendVerifiedBattleTagInvite", send_verified),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// INFERRED: the classic event names the character, because no BattleTag is modeled for a unit.
/// The modern clients do not have the event; what they show instead is UNKNOWN.
fn offer_invite(state: &mut LuaState, name: String) -> LuaResult<u32> {
    if name.is_empty() {
        return Ok(0);
    }
    borrow_state_mut(state)?.legacy_bnet.battle_tag_target = Some(name.clone());
    #[cfg(classic_client_api)]
    {
        let name = create_string(state, &name);
        dispatch_event_now(state, "BATTLETAG_INVITE_SHOW", &[name])?;
    }
    Ok(0)
}

fn check_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let other_player = !unit.eq_ignore_ascii_case("player")
        && resolve_unit_is_player(&*borrow_state(state)?, &unit);
    if !other_player {
        return Ok(0);
    }
    match unit_name_for(state, &unit)? {
        Some(name) => offer_invite(state, name),
        None => Ok(0),
    }
}

fn check_guild_member(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    offer_invite(state, name)
}

/// `C_BattleNet.BNCheckBattleTagInviteToRecentAlly(guid)`, for a known recent ally.
#[cfg(modern_retail_api)]
pub(crate) fn check_recent_ally(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .recent_allies
        .entries
        .iter()
        .map(|ally| &ally.character_data)
        .find(|character| character.guid == guid)
        .map(|character| character.full_name.clone());
    offer_invite(state, name.unwrap_or_default())
}

/// Sends the invite that the last check offered.
pub(crate) fn send_verified(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(name) = sim.legacy_bnet.battle_tag_target.take() {
        record_invite(&mut sim, &name, String::new());
    }
    Ok(0)
}
