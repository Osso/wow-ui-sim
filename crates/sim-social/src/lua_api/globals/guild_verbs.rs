//! Guild verbs that mutate `WorldState.guild_*` and dispatch
//! `GUILD_ROSTER_UPDATE` / `GUILD_MOTD` / `GUILD_CHALLENGE_UPDATED`.
//!
//! Migrates 8 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `GuildInvite(name)` — appends a GuildMember at the lowest rank.
//!   Fires `GUILD_ROSTER_UPDATE`.
//! - `GuildUninvite(name)`         — remove by name. Fires `GUILD_ROSTER_UPDATE`.
//! - `GuildKick(name)`             — alias of `GuildUninvite`.
//! - `GuildLeave()` — clears guild identity + roster.
//!   Fires `GUILD_ROSTER_UPDATE` and `PLAYER_GUILD_UPDATE`.
//! - `GuildPromote(name)` — decrement member's rank_index (minimum 1).
//!   Fires `GUILD_ROSTER_UPDATE`.
//! - `GuildSetMOTD(text)`          — write `world.guild_motd`. Fires `GUILD_MOTD` and
//!   `GUILD_ROSTER_UPDATE`.
//! - `RequestGuildRoster()`        — `C_GuildInfo.GuildRoster`. Fires `GUILD_ROSTER_UPDATE`.
//! - `RequestGuildChallengeInfo()` — fires `GUILD_CHALLENGE_UPDATED`.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::globals::guild_info::{
    guild_roster, queue_guild_change, queue_member_change, queue_roster_update, set_motd,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::state_types::{GuildMember, WorldState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};
use sim_base::lua_api::globals::guild_verbs::lowest_rank_index;
pub(super) use sim_base::lua_api::globals::guild_verbs::rank_index_of_name;

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

/// `GuildInvite(name)` — append a GuildMember at the lowest rank.
pub(crate) fn guild_invite(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    {
        let mut st = borrow_state_mut(state)?;
        let rank = lowest_rank_index(&st.world);
        st.world.guild_members.push(GuildMember {
            name,
            guid: None,
            rank_index: rank,
            online: true,
            offline_hours: 0,
        });
        st.world.guild_num_members = st.world.guild_num_members.saturating_add(1);
    }
    queue_member_change(&mut *borrow_state_mut(state)?);
    Ok(0)
}

/// `GuildUninvite(name)` — remove by name. Silent no-op when missing.
pub(crate) fn guild_uninvite(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    let removed = {
        let mut st = borrow_state_mut(state)?;
        let before = st.world.guild_members.len();
        st.world.guild_members.retain(|m| m.name != name);
        if before != st.world.guild_members.len() {
            st.world.guild_num_members = st.world.guild_num_members.saturating_sub(1);
            true
        } else {
            false
        }
    };
    if removed {
        queue_guild_change(&mut *borrow_state_mut(state)?);
    }
    Ok(0)
}

/// `GuildKick(name)` — alias of `GuildUninvite`.
fn guild_kick(state: &mut LuaState) -> LuaResult<u32> {
    guild_uninvite(state)
}

/// `C_GuildInfo.Leave()` — the player has no guild any more. Without a guild nothing happens.
/// INFERRED: the roster update follows `PLAYER_GUILD_UPDATE`.
pub fn guild_leave(state: &mut LuaState) -> LuaResult<u32> {
    lose_guild(state, queue_member_change)
}

/// The player has no guild any more; `announce` queues the roster events.
pub(crate) fn lose_guild(state: &mut LuaState, announce: fn(&mut SimState)) -> LuaResult<u32> {
    {
        let mut st = borrow_state_mut(state)?;
        if st.world.guild_name.is_none() {
            return Ok(0);
        }
        clear_guild_state(&mut st.world);
        announce(&mut st);
    }
    fire_player_guild_update(state)?;
    Ok(0)
}

fn clear_guild_state(world: &mut WorldState) {
    world.guild_info_details = None;
    world.guild_name = None;
    world.guild_rank = None;
    world.guild_num_members = 0;
    world.guild_members.clear();
    world.guild_motd.clear();
    world.supplied_guild_club_id = None;
    world.guild_is_officer = false;
}

/// The player joins a guild. The own row is the only member until the host supplies a roster; the first
/// row is the player. INFERRED: an unknown rank name gives the lowest rank, and the roster update follows
/// `PLAYER_GUILD_UPDATE`.
pub(crate) fn join_guild(
    state: &mut LuaState,
    name: String,
    rank: String,
    num_members: i32,
) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let sim = &mut *sim;
        start_guild(sim);
        let own_row = own_guild_member(sim, &rank);
        let world = &mut sim.world;
        world.guild_player_rank = own_row.rank_index as usize - 1;
        world.guild_members = vec![own_row];
        world.guild_name = Some(name);
        world.guild_rank = Some(rank);
        world.guild_num_members = num_members;
        queue_member_change(sim);
    }
    fire_player_guild_update(state)
}

/// The player founds a guild: he is the guild master, and the signers have the lowest rank. INFERRED: the
/// events of a join.
pub(crate) fn found_guild(
    state: &mut LuaState,
    name: String,
    signers: Vec<String>,
) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let sim = &mut *sim;
        start_guild(sim);
        let master = sim.world.guild_ranks.first();
        let master = master.map(|rank| rank.name.clone()).unwrap_or_default();
        let own_row = own_guild_member(sim, &master);
        let world = &mut sim.world;
        let lowest = world.guild_ranks.len() as i32;
        let others = signers.into_iter().map(|name| GuildMember {
            name,
            guid: None,
            rank_index: lowest,
            online: true,
            offline_hours: 0,
        });
        world.guild_player_rank = own_row.rank_index as usize - 1;
        world.guild_members = std::iter::once(own_row).chain(others).collect();
        world.guild_num_members = world.guild_members.len() as i32;
        world.guild_name = Some(name);
        world.guild_rank = Some(master);
        queue_member_change(sim);
    }
    fire_player_guild_update(state)
}

/// The data before the first member of another guild.
fn start_guild(sim: &mut SimState) {
    clear_guild_state(&mut sim.world);
    // The club of the old guild goes away with its members.
    sim.clubs.sync_guild(&sim.world);
    sim.world.supply_guild_ranks();
}

fn own_guild_member(sim: &SimState, rank: &str) -> GuildMember {
    GuildMember {
        name: sim.player.name.clone(),
        guid: existing_guid_for_unit(sim, "player"),
        rank_index: rank_index_of_name(&sim.world, rank),
        online: true,
        offline_hours: 0,
    }
}

/// The guild of the player changed; the payload is the unit.
fn fire_player_guild_update(state: &mut LuaState) -> LuaResult<()> {
    let player = create_string(state, "player");
    dispatch_event_now(state, "PLAYER_GUILD_UPDATE", &[player])
}

/// `GuildPromote(name)` — bump the named member up one rank (minimum 1 =
/// Guild Master). Silent no-op for unknown names.
pub(crate) fn guild_promote(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = required_string(state, 1) else {
        return Ok(0);
    };
    let promoted = {
        let mut st = borrow_state_mut(state)?;
        let Some(member) = st.world.guild_members.iter_mut().find(|m| m.name == name) else {
            return Ok(0);
        };
        if member.rank_index <= 1 {
            return Ok(0);
        }
        member.rank_index -= 1;
        true
    };
    if promoted {
        queue_guild_change(&mut *borrow_state_mut(state)?);
    }
    Ok(0)
}

/// `ReplaceGuildMaster()` — the player takes the leadership of an absent guild master, who gets the
/// second rank (INFERRED). `CanReplaceGuildMaster` must permit it.
fn replace_guild_master(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if !std::mem::take(&mut sim.can_replace_guild_master) {
        return Ok(0);
    }
    let world = &mut sim.world;
    for member in &mut world.guild_members {
        member.rank_index = member.rank_index.max(2);
    }
    if let Some(player) = world.guild_members.first_mut() {
        player.rank_index = 1;
    }
    world.guild_player_rank = 0;
    world.guild_rank = world.guild_ranks.first().map(|rank| rank.name.clone());
    queue_guild_change(&mut sim);
    Ok(0)
}

/// `A_Admin.SetCanReplaceGuildMaster(allowed?)` — no argument means true.
pub fn admin_set_can_replace_guild_master(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = Option::<bool>::from_stack(state, 1)?.unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    sim.can_replace_guild_master = allowed;
    queue_roster_update(&mut sim);
    Ok(0)
}

/// `RequestGuildChallengeInfo()` — fire `GUILD_CHALLENGE_UPDATED` synchronously.
/// `CommunitiesGuildInfoFrame_OnLoad` calls this immediately after registering
/// the event, expecting the OnEvent handler to run before the panel is shown.
/// Queueing the event leaves the four challenge rows visible with empty labels
/// because `_UpdateChallenges` never runs in time.
fn request_guild_challenge_info(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "GUILD_CHALLENGE_UPDATED", &[])?;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    crate::c_api::guild_charter::register(lua.state_mut())?;
    LuaApiMut::register_function(
        lua,
        "TurnInGuildCharter",
        crate::c_api::guild_charter::turn_in,
    )?;
    LuaApiMut::register_function(lua, "GuildInvite", guild_invite)?;
    LuaApiMut::register_function(lua, "GuildUninvite", guild_uninvite)?;
    if ACTIVE.ships_api_documentation() {
        LuaApiMut::register_function(lua, "ReplaceGuildMaster", replace_guild_master)?;
    }
    LuaApiMut::register_function(lua, "GuildKick", guild_kick)?;
    LuaApiMut::register_function(lua, "GuildLeave", guild_leave)?;
    LuaApiMut::register_function(lua, "GuildQuit", guild_leave)?;
    LuaApiMut::register_function(lua, "GuildPromote", guild_promote)?;
    LuaApiMut::register_function(lua, "GuildSetMOTD", set_motd)?;
    LuaApiMut::register_function(lua, "RequestGuildRoster", guild_roster)?;
    LuaApiMut::register_function(
        lua,
        "RequestGuildChallengeInfo",
        request_guild_challenge_info,
    )?;
    Ok(())
}
