//! Guild actions of the Wrath social frame over the shared roster.

use super::flag_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{GuildMember, GuildMemberNotes};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::LuaResult;
use std::cmp::Ordering;

fn roster_changed(sim: &mut SimState) {
    sim.events.push_simple("GUILD_ROSTER_UPDATE");
}

/// A lower rank has a higher index; the lowest rank is the last one.
pub(super) fn guild_demote(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    let lowest = sim.world.guild_ranks.len() as i32;
    let member = sim.world.guild_members.iter_mut().find(|m| m.name == name);
    if let Some(member) = member.filter(|member| member.rank_index < lowest) {
        member.rank_index += 1;
        roster_changed(&mut sim);
    }
    Ok(0)
}

pub(super) fn set_guild_roster_show_offline(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let show = flag_argument(state, value);
    let mut sim = borrow_state_mut(state)?;
    sim.guild_roster_show_offline = show;
    roster_changed(&mut sim);
    Ok(0)
}

type MemberOrder = fn(&GuildMember, &GuildMember) -> Ordering;

/// Level, class, zone and note are equal for all members in this model or not sortable yet.
fn member_order(column: &str) -> Option<MemberOrder> {
    match column {
        "name" => Some(|a, b| a.name.cmp(&b.name)),
        "rank" => Some(|a, b| a.rank_index.cmp(&b.rank_index)),
        "online" => Some(|a, b| b.online.cmp(&a.online)),
        _ => None,
    }
}

/// A second call for the same column reverses the order.
fn sort_members(members: &mut Vec<GuildMember>, order: MemberOrder) {
    let mut sorted = members.clone();
    sorted.sort_by(order);
    if sorted
        .iter()
        .map(|m| &m.name)
        .eq(members.iter().map(|m| &m.name))
    {
        sorted.reverse();
    }
    *members = sorted;
}

/// The selected member stays selected at its new index.
pub(super) fn sort_guild_roster(state: &mut LuaState) -> LuaResult<u32> {
    let column = String::from_stack(state, 1)?;
    let Some(order) = member_order(&column) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let slot = sim.guild_roster_selection.checked_sub(1);
    let selected = slot.and_then(|slot| sim.world.guild_members.get(slot));
    let selected = selected.map(|member| member.name.clone());
    sort_members(&mut sim.world.guild_members, order);
    if let Some(name) = selected {
        let slot = sim.world.guild_members.iter().position(|m| m.name == name);
        sim.guild_roster_selection = slot.map_or(0, |slot| slot + 1);
    }
    roster_changed(&mut sim);
    Ok(0)
}

fn member_at(state: &mut LuaState) -> LuaResult<Option<String>> {
    let index = i32::from_stack(state, 1)?;
    let slot = usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
    let sim = borrow_state(state)?;
    Ok(slot
        .and_then(|slot| sim.world.guild_members.get(slot))
        .map(|member| member.name.clone()))
}

fn set_note(state: &mut LuaState, edit: fn(&mut GuildMemberNotes, String)) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let Some(name) = member_at(state)? else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    edit(sim.world.guild_member_notes.entry(name).or_default(), text);
    roster_changed(&mut sim);
    Ok(0)
}

pub(super) fn set_public_note(state: &mut LuaState) -> LuaResult<u32> {
    set_note(state, |notes, text| notes.public = text)
}

pub(super) fn set_officer_note(state: &mut LuaState) -> LuaResult<u32> {
    set_note(state, |notes, text| notes.officer = text)
}
