//! Selection, order and offline times of the guild list in the classic social frame.
use crate::lua_api::globals::guild_info::queue_roster_update;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state_types::{GuildMember, WorldState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetGuildRosterSelection", get_selection)?;
    LuaApiMut::register_function(lua, "SetGuildRosterSelection", set_selection)?;
    LuaApiMut::register_function(lua, "SetGuildRosterShowOffline", set_show_offline)?;
    LuaApiMut::register_function(lua, "SortGuildRoster", sort_roster)?;
    LuaApiMut::register_function(lua, "GetGuildRosterLastOnline", get_last_online)?;
    Ok(())
}

fn get_selection(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let selection = if sim.guild_roster_selection <= sim.world.guild_members.len() {
        sim.guild_roster_selection
    } else {
        0
    };
    drop(sim);
    state.push(Val::Num(selection as f64));
    Ok(1)
}

fn set_selection(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.guild_roster_selection = usize::try_from(index)
        .ok()
        .filter(|index| *index <= sim.world.guild_members.len())
        .unwrap_or(0);
    Ok(0)
}

fn set_show_offline(state: &mut LuaState) -> LuaResult<u32> {
    let show = match stack_val(state, 1) {
        Val::Num(number) => number != 0.0,
        other => other.is_truthy(),
    };
    let mut sim = borrow_state_mut(state)?;
    sim.guild_roster_show_offline = show;
    queue_roster_update(&mut sim);
    Ok(0)
}

/// `members` in the order of `column`; `None` for a column without an order. Level, class and zone
/// are equal for all members of this model.
fn sort_by_column(world: &WorldState, members: &mut [&GuildMember], column: &str) -> Option<()> {
    let public_note = |member: &&GuildMember| {
        let notes = world.guild_member_notes.get(&member.name);
        notes.map(|notes| notes.public.clone())
    };
    match column {
        "name" => members.sort_by(|a, b| a.name.cmp(&b.name)),
        "rank" => members.sort_by_key(|member| member.rank_index),
        "note" => members.sort_by_cached_key(public_note),
        "online" => members.sort_by_key(|member| (!member.online, member.offline_hours)),
        _ => return None,
    }
    Some(())
}

/// The members in the order of the guild list. `guild_members` keeps the player first.
fn listed_members(world: &WorldState) -> Vec<&GuildMember> {
    let mut members: Vec<_> = world.guild_members.iter().collect();
    if let Some((column, reversed)) = &world.guild_roster_sort {
        sort_by_column(world, &mut members, column);
        if *reversed {
            members.reverse();
        }
    }
    members
}

pub(crate) fn listed_member(world: &WorldState, zero_based: usize) -> Option<&GuildMember> {
    listed_members(world).get(zero_based).copied()
}

/// A second call for the same column reverses the order. The selected member stays selected at its
/// new index.
fn sort_roster(state: &mut LuaState) -> LuaResult<u32> {
    let column = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sort_by_column(&sim.world, &mut [], &column).is_none() {
        return Ok(0);
    }
    let slot = sim.guild_roster_selection.checked_sub(1);
    let selected = slot.and_then(|slot| listed_member(&sim.world, slot));
    let selected = selected.map(|member| member.name.clone());
    let reversed = sim.world.guild_roster_sort == Some((column.clone(), false));
    sim.world.guild_roster_sort = Some((column, reversed));
    let members = listed_members(&sim.world);
    let slot = members
        .iter()
        .position(|member| Some(&member.name) == selected.as_ref());
    sim.guild_roster_selection = slot.map_or(0, |slot| slot + 1);
    queue_roster_update(&mut sim);
    Ok(0)
}

/// Years, months, days and hours. INFERRED: 365 days for a year, 30 for a month.
fn get_last_online(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let slot = usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
    let hours = {
        let sim = borrow_state(state)?;
        let member = slot.and_then(|slot| listed_member(&sim.world, slot));
        let Some(member) = member.filter(|member| !member.online) else {
            return Ok(0);
        };
        member.offline_hours
    };
    let days = hours / 24;
    for value in [days / 365, days % 365 / 30, days % 365 % 30, hours % 24] {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(4)
}
