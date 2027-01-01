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
/// builds its tooltip again on the event. INFERRED: a list that stays empty has no event.
fn get_guild_achievement_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    if receive_members(&mut *borrow_state_mut(state)?, achievement_id) {
        let id = Val::Num(f64::from(achievement_id));
        dispatch_event_now(state, "RECEIVED_ACHIEVEMENT_MEMBER_LIST", &[id])?;
    }
    Ok(0)
}

/// INFERRED default: the whole guild earned a completed guild achievement.
fn receive_members(sim: &mut SimState, achievement_id: i32) -> bool {
    let is_guild = (sim.achievements.get(&achievement_id)).is_some_and(|info| info.is_guild);
    let is_earned = is_guild && sim.world.earned_achievements.contains(&achievement_id);
    let members = (sim.guild_achievement_members.entry(achievement_id)).or_default();
    if members.is_empty() && is_earned {
        members.extend(
            sim.world
                .guild_members
                .iter()
                .map(|member| member.name.clone()),
        );
    }
    !members.is_empty()
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildAchievementMembers", set_guild_achievement_members)
}

/// `A_Admin.SetGuildAchievementMembers(achievementID, name...)`.
fn set_guild_achievement_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let count = i32::try_from(state.top - state.base).unwrap_or(i32::MAX);
    let names = (2..=count).map(|index| String::from_stack(state, index));
    let names = names.collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?
        .guild_achievement_members
        .insert(achievement_id, names);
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
    match name {
        Some(text) => {
            let val = create_string(state, &text);
            state.push(val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}
