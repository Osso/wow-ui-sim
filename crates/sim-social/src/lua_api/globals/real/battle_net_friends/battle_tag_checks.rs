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
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
    let unit = text_or_usage(state, "BNCheckBattleTagInviteToUnit(\"unit\")")?;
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
    let name = text_or_usage(state, "BNCheckBattleTagInviteToGuildMember(\"name\")")?;
    offer_invite(state, name)
}

/// VERIFIED (answer 541): a number is read as text, another type gives the usage error.
fn text_or_usage(state: &mut LuaState, usage: &str) -> LuaResult<String> {
    let value = stack_val(state, 1);
    match value {
        Val::Num(_) => Ok(value.to_string()),
        _ => val_to_string(state, value)
            .ok_or_else(|| plain_usage_error(state, &format!("Usage: {usage}"))),
    }
}

/// INFERRED (answer 541): the native function reads its GUID and does nothing else.
#[cfg(modern_retail_api)]
pub(crate) fn check_recent_ally(state: &mut LuaState) -> LuaResult<u32> {
    match stack_val(state, 1) {
        Val::Str(_) => Ok(0),
        _ => Err(usage_error(
            state,
            1,
            "Usage: C_BattleNet.BNCheckBattleTagInviteToRecentAlly(recentAllyGUID)",
        )),
    }
}

/// Sends the invite that the last check offered.
pub(crate) fn send_verified(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(name) = sim.legacy_bnet.battle_tag_target.take() {
        record_invite(&mut sim, &name, String::new());
    }
    Ok(0)
}
