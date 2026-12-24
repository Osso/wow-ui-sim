//! Legacy Battle.net requests of the Mists, Era and Anniversary friends panel and unit menus.
//! No Battle.net server is contacted. INFERRED: each call records its local request.

use super::classic::{friend_at, primary_account};
use crate::lua_api::globals::group_queries::unit_name_for;
use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_probes::resolve_unit_is_player;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 7] = [
        ("BNSendFriendInvite", send_invite),
        ("BNSendFriendInviteByID", send_invite_by_id),
        ("BNCheckBattleTagInviteToUnit", check_unit),
        ("BNCheckBattleTagInviteToGuildMember", check_guild_member),
        ("BNSendVerifiedBattleTagInvite", send_verified),
        ("BNRequestInviteFriend", request_group_invite),
        ("BNSummonFriendByIndex", summon_friend),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// Records one outgoing request for each recipient.
fn record_invite(sim: &mut SimState, recipient: &str, message: String) {
    let recipient = recipient.trim();
    let sent = sim
        .bnet_outgoing_friend_requests
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case(recipient));
    if !recipient.is_empty() && !sent {
        sim.bnet_outgoing_friend_requests
            .push((recipient.to_string(), message));
    }
}

fn send_invite(state: &mut LuaState) -> LuaResult<u32> {
    let recipient = String::from_stack(state, 1)?;
    let message = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    record_invite(&mut *borrow_state_mut(state)?, &recipient, message);
    Ok(0)
}

/// The ID comes from `BNGetFOFInfo`.
fn send_invite_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let mut sim = borrow_state_mut(state)?;
    let name = sim
        .world
        .friend_of_friend_rows
        .values()
        .flatten()
        .find(|row| row.id == id)
        .map(|row| row.account_name.clone());
    if let Some(name) = name {
        record_invite(&mut sim, &name, String::new());
    }
    Ok(0)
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
    let name = unit_name_for(state, &unit)?;
    offer_invite(state, name)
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

fn request_group_invite(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let online = sim
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .any(|account| account.game_account_id == id && account.is_online);
    if online {
        sim.legacy_bnet.group_invite_requests.push(id);
    }
    Ok(0)
}

fn summon_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(friend) = friend_at(state, index)? else {
        return Ok(0);
    };
    if primary_account(&friend).is_some_and(|account| account.can_summon) {
        let mut sim = borrow_state_mut(state)?;
        sim.legacy_bnet.summon_requests.push(friend.bnet_account_id);
    }
    Ok(0)
}
