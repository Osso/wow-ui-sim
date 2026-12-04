//! INFERRED local guild-member rank mutation, not a remote guild request.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, vm::state::LuaState};

pub(crate) fn set_guild_rank_order(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    if assign_rank(&mut *borrow_state_mut(state)?, &guid, rank) {
        crate::lua_api::script_helpers::fire_named_event_state(state, "GUILD_ROSTER_UPDATE", &[]);
    }
    Ok(0)
}

fn assign_rank(sim: &mut crate::lua_api::SimState, guid: &str, rank: i32) -> bool {
    let world = &mut sim.world;
    let Some(actor) = world.guild_members.first().map(|member| member.rank_index) else {
        return false;
    };
    if actor > 2 || rank <= actor || rank as usize > world.guild_ranks.len() {
        return false;
    }
    let Some(member) = world
        .guild_members
        .iter_mut()
        .find(|member| member.guid.as_deref() == Some(guid))
    else {
        return false;
    };
    if member.rank_index <= actor || member.rank_index == rank {
        return false;
    }
    member.rank_index = rank;
    true
}
