//! The members who earned a guild achievement. Contract: `docs/specs/guild-achievement-members.md`.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};

pub(super) fn register(state: &mut LuaState, globals: GcRef<Table>) -> LuaResult<()> {
    let functions: [(&str, RustFn); 3] = [
        (
            "GetGuildAchievementNumMembers",
            get_guild_achievement_num_members,
        ),
        ("GetGuildAchievementMembers", get_guild_achievement_members),
        (
            "GetGuildAchievementMemberInfo",
            get_guild_achievement_member_info,
        ),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, globals, name, function)?;
    }
    Ok(())
}

fn get_guild_achievement_num_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let count = borrow_state(state)?
        .guild_achievement_members
        .get(&achievement_id)
        .map(|members| members.len() as i32)
        .unwrap_or(0);
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Stock: `AchievementFrameAchievements_CheckGuildMembersTooltip` asks for a list without members and
/// builds its tooltip again on the event. An empty reply has the event too, and a list that came is not asked
/// for again (VERIFIED on Retail and Forever, clean room 657, 5).
fn get_guild_achievement_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    if receive_members(&mut *borrow_state_mut(state)?, achievement_id) {
        dispatch_list(state, achievement_id)?;
    }
    Ok(0)
}

fn dispatch_list(state: &mut LuaState, achievement_id: i32) -> LuaResult<()> {
    let id = Val::Num(f64::from(achievement_id));
    dispatch_event_now(state, "RECEIVED_ACHIEVEMENT_MEMBER_LIST", &[id])
}

/// INFERRED default: the whole guild earned a completed guild achievement.
/// The client sends nothing for an achievement of the player.
fn receive_members(sim: &mut SimState, achievement_id: i32) -> bool {
    let is_guild = (sim.achievements.get(&achievement_id)).is_some_and(|info| info.is_guild);
    if !is_guild || sim.guild_achievement_members.contains_key(&achievement_id) {
        return false;
    }
    let is_earned = sim.world.earned_achievements.contains(&achievement_id);
    let roster = sim.world.guild_members.iter().filter(|_| is_earned);
    let members = roster.map(|member| member.name.clone()).collect();
    sim.guild_achievement_members
        .insert(achievement_id, members);
    true
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildAchievementMembers", set_guild_achievement_members)
}

/// `A_Admin.SetGuildAchievementMembers(achievementID, name...)`: the list of the server comes.
fn set_guild_achievement_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let count = i32::try_from(state.top - state.base).unwrap_or(i32::MAX);
    let names = (2..=count).map(|index| String::from_stack(state, index));
    let names = names.collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?
        .guild_achievement_members
        .insert(achievement_id, names);
    dispatch_list(state, achievement_id)?;
    Ok(0)
}

fn get_guild_achievement_member_info(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let name = {
        let sim = borrow_state(state)?;
        sim.guild_achievement_members
            .get(&achievement_id)
            .and_then(|members| {
                usize::try_from(index - 1)
                    .ok()
                    .and_then(|idx| members.get(idx))
            })
            .cloned()
    };
    let Some(name) = name else { return Ok(0) };
    let name = create_string(state, &name);
    state.push(name);
    Ok(1)
}
