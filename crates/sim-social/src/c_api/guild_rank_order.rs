//! INFERRED local guild-member rank mutation, not a remote guild request.
use crate::lua_api::SimState;
use crate::lua_api::globals::guild_info::queue_guild_change;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state_types::{GuildMember, WorldState};
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, vm::state::LuaState};

pub(crate) fn set_guild_rank_order(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    super::club_members::sync_guild(state)?;
    let sim = &mut *borrow_state_mut(state)?;
    if assign_rank(sim, &guid, rank) {
        queue_guild_change(sim);
    }
    Ok(0)
}

fn assign_rank(sim: &mut SimState, guid: &str, rank: i32) -> bool {
    let Some(name) = member_name_for_guid(&sim.clubs, guid) else {
        return false;
    };
    assign_member_rank(&mut sim.world, name, rank)
}

/// Whether the member got another rank.
pub(crate) fn assign_member_rank(world: &mut WorldState, name: &str, rank: i32) -> bool {
    let position = world.guild_members.iter().position(|m| m.name == name);
    let Some(position) = position else {
        return false;
    };
    let member = &world.guild_members[position];
    if member.rank_index == rank || !rank_is_assignable(world, member, rank) {
        return false;
    }
    world.guild_members[position].rank_index = rank;
    true
}

/// INFERRED: the first two ranks give ranks below their own to members below them.
pub(crate) fn rank_is_assignable(world: &WorldState, member: &GuildMember, rank: i32) -> bool {
    let Some(actor) = world.guild_members.first().map(|own| own.rank_index) else {
        return false;
    };
    let exists = usize::try_from(rank).is_ok_and(|rank| rank <= world.guild_ranks.len());
    actor <= 2 && member.rank_index > actor && rank > actor && exists
}

fn member_name_for_guid<'a>(
    clubs: &'a super::club_model::ClubState,
    guid: &str,
) -> Option<&'a str> {
    let guild = clubs.guild()?;
    guild
        .members
        .iter()
        .find(|member| member.guid.as_deref() == Some(guid))
        .map(|member| member.name.as_str())
}
