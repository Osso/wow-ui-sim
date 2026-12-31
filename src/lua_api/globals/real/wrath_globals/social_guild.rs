//! Guild actions of the Wrath social frame over the shared roster.

use crate::lua_api::globals::guild_info::queue_roster_update;
use crate::lua_api::globals::real::legacy_guild_roster::listed_member;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state_types::GuildMemberNotes;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// A lower rank has a higher index; the lowest rank is the last one.
pub(super) fn guild_demote(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    let lowest = sim.world.guild_ranks.len() as i32;
    let member = sim.world.guild_members.iter_mut().find(|m| m.name == name);
    if let Some(member) = member.filter(|member| member.rank_index < lowest) {
        member.rank_index += 1;
        queue_roster_update(&mut sim);
    }
    Ok(0)
}

fn member_at(state: &mut LuaState) -> LuaResult<Option<String>> {
    let index = i32::from_stack(state, 1)?;
    let slot = usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
    let sim = borrow_state(state)?;
    Ok(slot
        .and_then(|slot| listed_member(&sim.world, slot))
        .map(|member| member.name.clone()))
}

fn set_note(state: &mut LuaState, edit: fn(&mut GuildMemberNotes, String)) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let Some(name) = member_at(state)? else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    edit(sim.world.guild_member_notes.entry(name).or_default(), text);
    queue_roster_update(&mut sim);
    Ok(0)
}

pub(super) fn set_public_note(state: &mut LuaState) -> LuaResult<u32> {
    set_note(state, |notes, text| notes.public = text)
}

pub(super) fn set_officer_note(state: &mut LuaState) -> LuaResult<u32> {
    set_note(state, |notes, text| notes.officer = text)
}
