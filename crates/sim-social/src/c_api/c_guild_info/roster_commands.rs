//! Guild commands of Mists, Era and Anniversary that change the roster of the player.
//!
//! The first roster member is the player and rank 1 is the guild master, as in
//! `IsGuildLeader`. `GuildInfoDocumentation.lua:47, 56, 310, 329`. A command that the rank
//! of the player does not permit changes nothing. `protected_globals` refuses tainted callers.

use super::read_guild_name;
use crate::lua_api::globals::guild_info::{queue_guild_change, queue_roster_update};
use crate::lua_api::globals::guild_verbs::lose_guild;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::WorldState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn};

const GUILD_MASTER: i32 = 1;
const SECOND_RANK: i32 = 2;

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let methods: [(&'static str, RustFn); 5] = [
        ("Demote", demote),
        ("Disband", disband),
        ("RemoveFromGuild", remove_from_guild),
        ("SetLeader", set_leader),
        ("SetNote", set_note),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    Ok(())
}

fn player_rank(world: &WorldState) -> Option<i32> {
    world.guild_name.as_ref()?;
    world.guild_members.first().map(|member| member.rank_index)
}

fn member_index(world: &WorldState, name: &str) -> Option<usize> {
    let name = name.to_lowercase();
    let mut members = world.guild_members.iter();
    members.position(|member| member.name.to_lowercase() == name)
}

fn demote(state: &mut LuaState) -> LuaResult<u32> {
    let name = read_guild_name(state, "Usage: C_GuildInfo.Demote(name)")?;
    demote_member(&mut *borrow_state_mut(state)?, &name);
    Ok(0)
}

/// `CanGuildDemote` permits the first two ranks; the member must be below the player.
fn demote_member(sim: &mut SimState, name: &str) {
    let lowest = sim.world.guild_ranks.len() as i32;
    let Some(own_rank) = player_rank(&sim.world).filter(|rank| *rank <= SECOND_RANK) else {
        return;
    };
    let Some(index) = member_index(&sim.world, name) else {
        return;
    };
    let member = &mut sim.world.guild_members[index];
    if member.rank_index > own_rank && member.rank_index < lowest {
        member.rank_index += 1;
        queue_guild_change(sim);
    }
}

fn set_leader(state: &mut LuaState) -> LuaResult<u32> {
    let name = read_guild_name(state, "Usage: C_GuildInfo.SetLeader(name)")?;
    pass_leadership(&mut *borrow_state_mut(state)?, &name);
    Ok(0)
}

/// INFERRED: the old guild master gets the second rank.
fn pass_leadership(sim: &mut SimState, name: &str) {
    let world = &mut sim.world;
    let new_leader = member_index(world, name).filter(|index| *index != 0);
    let (Some(GUILD_MASTER), Some(new_leader)) = (player_rank(world), new_leader) else {
        return;
    };
    world.guild_members[new_leader].rank_index = GUILD_MASTER;
    world.guild_members[0].rank_index = SECOND_RANK;
    world.guild_player_rank = 1;
    world.guild_rank = world.guild_ranks.get(1).map(|rank| rank.name.clone());
    queue_guild_change(sim);
}

fn disband(state: &mut LuaState) -> LuaResult<u32> {
    let is_leader = player_rank(&borrow_state(state)?.world) == Some(GUILD_MASTER);
    if !is_leader {
        return Ok(0);
    }
    lose_guild(state, queue_guild_change)
}

fn remove_from_guild(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    remove_member(&mut *borrow_state_mut(state)?, &guid);
    Ok(0)
}

/// The member must be below the player.
fn remove_member(sim: &mut SimState, guid: &str) {
    let world = &mut sim.world;
    let Some(own_rank) = player_rank(world) else {
        return;
    };
    let mut members = world.guild_members.iter();
    let Some(index) = members
        .position(|member| member.guid.as_deref() == Some(guid) && member.rank_index > own_rank)
    else {
        return;
    };
    world.guild_members.remove(index);
    world.guild_num_members = world.guild_num_members.saturating_sub(1);
    queue_guild_change(sim);
}

fn set_note(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let note = String::from_stack(state, 2)?;
    let is_public = bool::from_stack(state, 3)?;
    write_note(&mut *borrow_state_mut(state)?, &guid, note, is_public);
    Ok(0)
}

/// `CanEditPublicNote` permits each member; `CanEditOfficerNote` permits officers.
fn write_note(sim: &mut SimState, guid: &str, note: String, is_public: bool) {
    let world = &mut sim.world;
    if world.guild_name.is_none() || !(is_public || world.guild_is_officer) {
        return;
    }
    let mut members = world.guild_members.iter();
    let Some(member) = members.find(|member| member.guid.as_deref() == Some(guid)) else {
        return;
    };
    let notes = world
        .guild_member_notes
        .entry(member.name.clone())
        .or_default();
    match is_public {
        true => notes.public = note,
        false => notes.officer = note,
    }
    queue_roster_update(sim);
}
