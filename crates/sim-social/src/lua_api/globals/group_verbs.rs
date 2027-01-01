//! Group/party verbs that mutate `SimState.party_members` /
//! `party_group_active` and dispatch `GROUP_ROSTER_UPDATE` /
//! `READY_CHECK` events.
//!
//! Migrates 7 entries off `GLOBAL_NIL_STUBS` and adds one new global
//! (`InviteToGroup` was unregistered):
//!
//! - `InviteToGroup(name)`     — appends a synthesized member, sets
//!                                `party_group_active`, fires ROSTER.
//! - `AcceptGroup()`           — joins the group of the open invitation, fires ROSTER.
//! - `DeclineGroup()`          — ends the open invitation.
//! - `LeaveParty()`            — clears members + `party_group_active`,
//!                                fires ROSTER.
//! - `RemoveFromParty(name)`   — remove by name, fires ROSTER.
//! - `UninviteUnit(unit)`      — remove by unit token (partyN or name),
//!                                fires ROSTER.
//! - `KickUnit(unit)`          — alias of `UninviteUnit`.
//! - `ReadyCheck()`            — fires `READY_CHECK`.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::game_data::PartyMember;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::targeting_verbs::keep_selected_members;
use crate::lua_api::globals::unit_api::active_group_member_index;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::start_pools::{start_health, start_power};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub(crate) fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push_unique(name);
    Ok(())
}

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

/// A warrior with only a name. `level` is the level of the player.
pub(super) fn synthesize_party_member(name: String, level: i32) -> PartyMember {
    let class_index = 1;
    let health = start_health(level);
    let pool = start_power(class_index, level, 100);
    PartyMember {
        raid_subgroup: None,
        map_position: None,
        faction_group: None,
        #[cfg(feature = "retail-12-1-5")]
        pvp: None,
        guid: crate::lua_api::game_data::guid_for_player_name(&name),
        name,
        name_cached: true,
        connected: true,
        race_index: None,
        class_index,
        level,
        health,
        health_max: health,
        power: pool.current,
        power_max: pool.max,
        power_type: pool.power_type,
        power_type_name: pool.token.to_string(),
        dead_since: None,
        buffs: vec![],
        debuffs: vec![],
    }
}

/// `InviteToGroup(name)` — append a synthesized party member, flag the
/// group active. Silent no-op on empty / non-string input.
pub fn invite_to_group(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    {
        let mut st = borrow_state_mut(state)?;
        let level = st.player.level;
        st.party_members.push(synthesize_party_member(name, level));
        st.party_group_active = true;
    }
    push_event(state, "GROUP_ROSTER_UPDATE")?;
    Ok(0)
}

/// `C_PartyInfo.InviteUnit(targetName)` of all clients except Wrath. The simulator has no other
/// player, so the invited one accepts at once, as with `InviteToGroup`.
/// INFERRED: a member who is not the leader, a full group and a present member change nothing.
#[cfg(not(feature = "client-wrath"))]
pub fn invite_unit(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    if !name.is_empty() && invite_member(&mut *borrow_state_mut(state)?, name) {
        push_event(state, "GROUP_ROSTER_UPDATE")?;
    }
    Ok(0)
}

/// The members of a full party without the player.
#[cfg(not(feature = "client-wrath"))]
const PARTY_PEERS: usize = 4;

#[cfg(not(feature = "client-wrath"))]
fn invite_member(sim: &mut crate::lua_api::state::SimState, name: String) -> bool {
    const RAID_PEERS: usize = 39;
    if !sim.party_group_active {
        // The rows of an inactive group are supplied data, not members.
        sim.party_members.clear();
    }
    let peers = sim.party_members.len();
    let leads = peers == 0 || sim.party_leader_index.is_none();
    let raid = crate::lua_api::globals::unit_api::is_raid_group(sim);
    let limit = if raid { RAID_PEERS } else { PARTY_PEERS };
    let present = sim.party_members.iter().any(|member| member.name == name);
    if !leads || peers >= limit || present || name == sim.player.name {
        return false;
    }
    if peers == 0 {
        sim.party_leader_index = None;
    }
    let level = sim.player.level;
    sim.party_members.push(synthesize_party_member(name, level));
    sim.party_group_active = true;
    true
}

pub fn set_group_kind(sim: &mut crate::lua_api::state::SimState, raid: bool) {
    sim.party_is_raid = Some(raid);
    if !raid {
        // ASSUMPTION: the server sends a party without subgroups. The client itself clears none.
        sim.player_raid_subgroup = None;
        for member in &mut sim.party_members {
            member.raid_subgroup = None;
        }
    }
}

fn leads_group(sim: &crate::lua_api::state::SimState) -> bool {
    sim.party_group_active && sim.party_leader_index.is_none()
}

pub fn can_convert_to_raid(sim: &crate::lua_api::state::SimState) -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // PTR has the level of Retail (INFERRED). Forever needs level 1, which each player has.
    let minimum_level = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => 10,
        _ => 1,
    };
    let has_company = !cfg!(modern_retail_api) || !sim.party_members.is_empty();
    leads_group(sim)
        && !crate::lua_api::globals::unit_api::is_raid_group(sim)
        && has_company
        && sim.player.level >= minimum_level
}

/// Mists sends the request for each member count. What the server does with more than five members
/// is UNKNOWN; the raid stays.
#[cfg(not(feature = "client-wrath"))]
pub fn can_convert_to_party(sim: &crate::lua_api::state::SimState) -> bool {
    let peers = sim.party_members.len();
    let has_company = !cfg!(modern_retail_api) || peers > 0;
    leads_group(sim)
        && crate::lua_api::globals::unit_api::is_raid_group(sim)
        && has_company
        && peers <= PARTY_PEERS
}

/// `AcceptGroup()`: the group of the inviter replaces the roster. Without an open invitation the kept
/// roster is active again.
pub fn accept_group(state: &mut LuaState) -> LuaResult<u32> {
    let inviter = borrow_state_mut(state)?.world.party_invite.take();
    if let Some(name) = inviter {
        clear_party_roster(state)?;
        let mut sim = borrow_state_mut(state)?;
        let inviter = synthesize_party_member(name, sim.player.level);
        sim.party_members.push(inviter);
        sim.party_leader_index = Some(0);
    }
    borrow_state_mut(state)?.party_group_active = true;
    push_event(state, "GROUP_ROSTER_UPDATE")?;
    Ok(0)
}

/// `DeclineGroup()`. The stock dialog calls it also when it hides without an answer.
pub fn decline_group(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.party_invite = None;
    Ok(0)
}

/// `A_Admin.SetPartyInvite(name)`: a player invites the player to a group. Without a name the inviter
/// takes the invitation back.
pub fn set_party_invite(state: &mut LuaState) -> LuaResult<u32> {
    let inviter = Option::<String>::from_stack(state, 1)?.filter(|name| !name.is_empty());
    let previous = std::mem::replace(
        &mut borrow_state_mut(state)?.world.party_invite,
        inviter.clone(),
    );
    let Some(name) = inviter else {
        if previous.is_some() {
            dispatch_event_now(state, "PARTY_INVITE_CANCEL", &[])?;
        }
        return Ok(0);
    };
    let guid = crate::lua_api::game_data::guid_for_player_name(&name);
    let name = create_string(state, &name);
    state.push(name);
    let guid = create_string(state, &guid);
    state.pop();
    let no = Val::Bool(false);
    // The name, three offered roles, other realm, several roles, the GUID, quest session.
    let arguments = [name, no, no, no, no, no, guid, no];
    dispatch_event_now(state, "PARTY_INVITE_REQUEST", &arguments)?;
    Ok(0)
}

/// Clear roster and group metadata when the player leaves the group.
pub(crate) fn clear_party_roster(state: &mut LuaState) -> LuaResult<()> {
    let mut st = borrow_state_mut(state)?;
    keep_selected_members(&mut st);
    st.party_members.clear();
    st.raid_assignments.clear();
    st.player_raid_subgroup = None;
    st.party_group_active = false;
    st.party_is_raid = None;
    st.party_leader_index = None;
    st.is_party_lfg = false;
    st.party_lfg_slot = None;
    #[cfg(group_finder_api)]
    {
        st.party_lfg_observations = Default::default();
    }
    st.everyone_assistant = false;
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wrath"))]
    st.party_assistants.clear();
    #[cfg(feature = "retail-12-0-7")]
    st.party_assistant_exclusions.clear();
    Ok(())
}

/// Take one member out of the group. INFERRED: the local player leads after the leader left.
fn remove_member(sim: &mut crate::lua_api::state::SimState, index: usize) {
    keep_selected_members(sim);
    let member = sim.party_members.remove(index);
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wrath"))]
    sim.party_assistants.remove(&member.name);
    #[cfg(feature = "retail-12-0-7")]
    sim.party_assistant_exclusions.remove(&member.name);
    sim.raid_assignments
        .retain(|(_, name)| *name != member.name);
    sim.party_leader_index = match sim.party_leader_index {
        Some(leader) if leader == index => None,
        Some(leader) if leader > index => Some(leader - 1),
        leader => leader,
    };
}

pub(crate) fn remove_member_named(sim: &mut crate::lua_api::state::SimState, name: &str) -> bool {
    let index = sim
        .party_members
        .iter()
        .position(|member| member.name == name);
    if let Some(index) = index {
        remove_member(sim, index);
    }
    index.is_some()
}

/// `LeaveParty()` — clear members + active flag.
pub fn leave_party(state: &mut LuaState) -> LuaResult<u32> {
    clear_party_roster(state)?;
    push_event(state, "GROUP_ROSTER_UPDATE")?;
    Ok(0)
}

/// `RemoveFromParty(name)` — drop the first member whose name matches.
/// Silent no-op when missing or not present.
pub fn remove_from_party(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    if remove_member_named(&mut *borrow_state_mut(state)?, &name) {
        push_event(state, "GROUP_ROSTER_UPDATE")?;
    }
    Ok(0)
}

/// `UninviteUnit(unit)` — drop by unit token (`partyN`, `raidN`) or by
/// player name. Silent no-op when input is missing or unknown.
pub fn uninvite_unit(state: &mut LuaState) -> LuaResult<u32> {
    let Some(token) = required_string(state, 1) else {
        return Ok(0);
    };
    let removed = {
        let mut st = borrow_state_mut(state)?;
        if let Some(index) = active_group_member_index(&st, &token) {
            remove_member(&mut st, index);
            true
        } else {
            remove_member_named(&mut st, &token)
        }
    };
    if removed {
        push_event(state, "GROUP_ROSTER_UPDATE")?;
    }
    Ok(0)
}

/// `KickUnit(unit)` — alias for `UninviteUnit`.
pub fn kick_unit(state: &mut LuaState) -> LuaResult<u32> {
    uninvite_unit(state)
}

pub(crate) fn start_ready_check(state: &mut LuaState) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.ready_check.started_at = sim.clock_now();
        sim.ready_check.active = true;
        sim.ready_check.response = None;
    }
    dispatch_event_now(state, "READY_CHECK", &[])
}

pub(crate) fn confirm_ready_check(state: &mut LuaState, is_ready: bool) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.ready_check.active = false;
        sim.ready_check.response = Some(is_ready);
    }
    let player = create_string(state, "player");
    dispatch_event_now(
        state,
        "READY_CHECK_CONFIRM",
        &[player, rilua::Val::Bool(is_ready)],
    )?;
    dispatch_event_now(state, "READY_CHECK_FINISHED", &[])
}

pub fn expire_ready_check(state: &mut LuaState) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.ready_check.active || !sim.ready_check.remaining(sim.clock_now()).is_zero() {
            return Ok(());
        }
        sim.ready_check.active = false;
        sim.ready_check.response = None;
    }
    // INFERRED (R88h141): let the original finish handlers paint unanswered icons.
    dispatch_event_now(state, "READY_CHECK_FINISHED", &[rilua::Val::Bool(false)])
}

pub fn get_ready_check_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = {
        let sim = borrow_state(state)?;
        match sim.ready_check.response {
            Some(true) => "ready",
            Some(false) => "notready",
            None if !sim.ready_check.remaining(sim.clock_now()).is_zero() => "waiting",
            None => return Ok(0),
        }
    };
    let value = create_string(state, status);
    state.push(value);
    Ok(1)
}

pub fn get_ready_check_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = {
        let sim = borrow_state(state)?;
        sim.ready_check.remaining(sim.clock_now()).as_secs()
    };
    state.push(rilua::Val::Num(seconds as f64));
    Ok(1)
}

/// `ReadyCheck()` — start a ready check and fire `READY_CHECK`.
pub fn ready_check(state: &mut LuaState) -> LuaResult<u32> {
    start_ready_check(state)?;
    Ok(0)
}
