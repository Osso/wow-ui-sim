//! Legacy Battle.net requests of the Mists, Era and Anniversary friends panel and unit menus.
//! No Battle.net server is contacted. INFERRED: each call records its local request.

use super::requests::record_invite;
use crate::lua_api::globals::group_queries::unit_name_for;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_probes::resolve_unit_is_player;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 3] = [
        ("BNCheckBattleTagInviteToUnit", check_unit),
        ("BNCheckBattleTagInviteToGuildMember", check_guild_member),
        ("BNSendVerifiedBattleTagInvite", send_verified),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// INFERRED: the event names the character, because no BattleTag is modeled for a unit.
fn offer_invite(state: &mut LuaState, name: String) -> LuaResult<u32> {
    if name.is_empty() {
        return Ok(0);
    }
    borrow_state_mut(state)?.legacy_bnet.battle_tag_target = Some(name.clone());
    let name = create_string(state, &name);
    dispatch_event_now(state, "BATTLETAG_INVITE_SHOW", &[name])?;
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

/// Sends the invite that the last check offered.
fn send_verified(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(name) = sim.legacy_bnet.battle_tag_target.take() {
        record_invite(&mut sim, &name, String::new());
    }
    Ok(0)
}
