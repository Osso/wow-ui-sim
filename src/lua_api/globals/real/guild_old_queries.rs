//! Old guild globals of every client except Wrath that no stock file calls.
//!
//! Evidence: clean-room answer 651c. The simulator has no guild trade skill list, so its calls only
//! check their arguments and read an empty list.

use crate::c_api::guild_rank_order::{assign_member_rank, rank_is_assignable};
use crate::c_api::helpers::{checked, usage_number, usage_text};
use crate::lua_api::SimState;
use crate::lua_api::globals::guild_info::queue_roster_update;
use crate::lua_api::globals::real::legacy_guild_roster::listed_member;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state_types::{GuildMember, WorldState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

/// One-based position of "Requires Authenticator" (`GUILDCONTROL_OPTION18`) in the rank flags.
const REQUIRES_AUTHENTICATOR: usize = 18;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("CloseGuildRoster", checked::<()>),
    ("GetGuildBankBonusDepositMoney", push_zero),
    // The modeled members have no achievement points.
    ("GetGuildRosterLargestAchievementPoints", push_zero),
    ("GetGuildNewsSort", news_sort),
    ("GetGuildNewsMemberName", news_member_name),
    ("GuildMasterAbsent", guild_master_absent),
    ("IsInAuthenticatedRank", is_in_authenticated_rank),
    ("GuildControlGetRank", selected_rank),
    ("GetPromotionRank", promotion_rank),
    ("GetDemotionRank", demotion_rank),
    ("SetGuildMemberRank", set_member_rank),
    ("GetGuildMemberRecipes", request_member_recipes),
    ("GetNumGuildTradeSkill", push_zero),
    ("GetGuildTradeSkillInfo", |state| {
        one_number(state, "Usage: GetGuildTradeSkillInfo(index)")
    }),
    ("CollapseGuildTradeSkillHeader", |state| {
        one_number(state, "Usage: CollapseGuildTradeSkillHeader(skillID)")
    }),
    ("ExpandGuildTradeSkillHeader", |state| {
        one_number(state, "Usage: ExpandGuildTradeSkillHeader(skillID)")
    }),
    ("SetGuildTradeSkillCategoryFilter", |state| {
        one_number(state, "Usage: SetGuildTradeSkillCategoryFilter(skillID)")
    }),
    ("SetGuildTradeSkillItemNameFilter", |state| {
        one_text(state, "Usage: SetGuildTradeSkillItemNameFilter(filter)")
    }),
    ("SortGuildTradeSkill", |state| {
        one_text(state, "Usage: SortGuildTradeSkill(sortType)")
    }),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn one_number(state: &mut LuaState, usage: &str) -> LuaResult<u32> {
    usage_number(state, 1, usage)?;
    Ok(0)
}

fn one_text(state: &mut LuaState, usage: &str) -> LuaResult<u32> {
    usage_text(state, 1, usage)?;
    Ok(0)
}

fn push_zero(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn news_sort(state: &mut LuaState) -> LuaResult<u32> {
    let sorted = borrow_state(state)?.world.guild_news_sorted;
    state.push(Val::Bool(sorted));
    Ok(1)
}

/// The supplied news rows have no list of names, so a row gives nil for each name.
fn news_member_name(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetGuildNewsMemberName(newsIndex, nameIndex)";
    let row = usage_number(state, 1, USAGE)?;
    usage_number(state, 2, USAGE)?;
    let rows = borrow_state(state)?.world.guild_news.len();
    if !(1..=rows).contains(&(row as usize)) {
        return Ok(0);
    }
    state.push(Val::Nil);
    Ok(1)
}

/// INFERRED: absent in the state in which the client lets a member replace the guild master.
fn guild_master_absent(state: &mut LuaState) -> LuaResult<u32> {
    let absent = borrow_state(state)?.can_replace_guild_master;
    state.push(Val::Bool(absent));
    Ok(1)
}

fn is_in_authenticated_rank(state: &mut LuaState) -> LuaResult<u32> {
    let authenticated = own_rank_requires_authenticator(&borrow_state(state)?.world);
    state.push(Val::Bool(authenticated));
    Ok(1)
}

fn own_rank_requires_authenticator(world: &WorldState) -> bool {
    let own = world.guild_members.first();
    own.and_then(|own| usize::try_from(own.rank_index - 1).ok())
        .and_then(|rank| world.guild_ranks.get(rank))
        .and_then(|rank| rank.flags.get(REQUIRES_AUTHENTICATOR - 1))
        .is_some_and(|required| *required)
}

fn selected_rank(state: &mut LuaState) -> LuaResult<u32> {
    let rank = borrow_state(state)?.world.guild_selected_rank;
    state.push(Val::Num(f64::from(rank)));
    Ok(1)
}

fn promotion_rank(state: &mut LuaState) -> LuaResult<u32> {
    push_next_rank(state, -1, "Usage: GetPromotionRank(index)")
}

fn demotion_rank(state: &mut LuaState) -> LuaResult<u32> {
    push_next_rank(state, 1, "Usage: GetDemotionRank(index)")
}

/// INFERRED: the next rank in this direction, one-based as for `SetGuildMemberRank`.
fn push_next_rank(state: &mut LuaState, step: i32, usage: &str) -> LuaResult<u32> {
    let index = usage_number(state, 1, usage)?;
    let rank = roster_member(&*borrow_state(state)?, index).and_then(|(world, member)| {
        let rank = member.rank_index + step;
        rank_is_assignable(world, member, rank).then_some(rank)
    });
    state.push(rank.map_or(Val::Nil, |rank| Val::Num(f64::from(rank))));
    Ok(1)
}

fn roster_member(sim: &SimState, index: f64) -> Option<(&WorldState, &GuildMember)> {
    let position = (index as usize).checked_sub(1)?;
    let world: &WorldState = &sim.world;
    listed_member(world, position).map(|member| (world, member))
}

fn set_member_rank(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: SetGuildMemberRank(index, rank)";
    let index = usage_number(state, 1, USAGE)?;
    let rank = usage_number(state, 2, USAGE)? as i32;
    let mut sim = borrow_state_mut(state)?;
    let Some(name) = roster_member(&sim, index).map(|(_, member)| member.name.clone()) else {
        return Ok(0);
    };
    if assign_member_rank(&mut sim.world, &name, rank) {
        queue_roster_update(&mut sim);
    }
    Ok(0)
}

/// Asks the server for the recipes of a member of the roster.
fn request_member_recipes(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetGuildMemberRecipes(name, skillID)";
    usage_text(state, 1, USAGE)?;
    let skill_line = usage_number(state, 2, USAGE)? as i32;
    let Ok(name) = String::from_stack(state, 1) else {
        return Ok(0);
    };
    let world = &mut borrow_state_mut(state)?.world;
    let member = world
        .guild_members
        .iter()
        .find(|member| member.name == name);
    if let Some(guid) = member.and_then(|member| member.guid.clone()) {
        world.guild_recipe_member_requests.push((guid, skill_line));
    }
    Ok(0)
}
