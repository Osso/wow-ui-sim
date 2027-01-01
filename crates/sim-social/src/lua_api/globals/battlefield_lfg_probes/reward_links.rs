//! INFERRED legacy reward projections from the selected Group Finder consumers.

use super::{reward_display, reward_group};
use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::LfgTooltipReward;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetLFGDungeonRewardLink", dungeon_reward_link)?;
    LuaApiMut::register_function(lua, "GetLFGDungeonShortageRewardLink", shortage_reward_link)?;
    LuaApiMut::register_function(lua, "GetLFGDungeonShortageRewardInfo", shortage_reward_info)
}

fn dungeon_reward_link(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon = i32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let Some(reward) = reward_group(state, dungeon).and_then(|group| {
        let index = index.checked_sub(1)? as usize;
        group.rewards.get(index).cloned()
    }) else {
        return Ok(0);
    };
    if reward.is_currency {
        return currency_reward_link(state, &reward);
    }
    push_item_reward_link(state, reward.reward_id)
}

fn shortage_reward_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(reward) = query_shortage_reward(state)? else {
        return Ok(0);
    };
    push_item_reward_link(state, reward.reward_id)
}

fn shortage_reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(reward) = query_shortage_reward(state)? else {
        return Ok(0);
    };
    let display = reward_display(&*borrow_state(state)?, &reward);
    if reward.is_currency && display.is_none() {
        return Ok(0);
    }
    push_shortage_display(state, &reward, display);
    Ok(7)
}

fn push_shortage_display(
    state: &mut LuaState,
    reward: &LfgTooltipReward,
    display: Option<super::RewardDisplay>,
) {
    let (name, icon, kind, quality) = match display {
        Some((name, icon, quality, kind)) => (
            create_string(state, name),
            Val::Num(f64::from(icon)),
            kind,
            Val::Num(f64::from(quality)),
        ),
        None => (Val::Nil, Val::Nil, "item", Val::Nil),
    };
    let kind = create_string(state, kind);
    for value in [
        name,
        icon,
        Val::Num(f64::from(reward.quantity)),
        Val::Bool(false),
        kind,
        Val::Num(f64::from(reward.reward_id)),
        quality,
    ] {
        state.push(value);
    }
}

fn query_shortage_reward(state: &LuaState) -> LuaResult<Option<LfgTooltipReward>> {
    let dungeon = i32::from_stack(state, 1)?;
    let tier = u32::from_stack(state, 2)?;
    let index = u32::from_stack(state, 3)?;
    Ok(reward_group(state, dungeon).and_then(|group| {
        let rewards = group.shortage_rewards.get(tier.checked_sub(1)? as usize)?;
        rewards.get(index.checked_sub(1)? as usize).cloned()
    }))
}

fn push_item_reward_link(state: &mut LuaState, id: u32) -> LuaResult<u32> {
    let link = item_link_for_id(&*borrow_state(state)?, id);
    if link.is_none() {
        return Ok(0);
    }
    push_link(state, link)
}

fn currency_reward_link(state: &mut LuaState, reward: &LfgTooltipReward) -> LuaResult<u32> {
    let id = reward.reward_id as i32;
    if !borrow_state(state)?.currency_info.contains_key(&id) {
        return Ok(0);
    }
    let link = crate::c_api::item_spell::build_currency_link(state, id, reward.quantity)?;
    push_link(state, Some(link))
}

fn push_link(state: &mut LuaState, link: Option<String>) -> LuaResult<u32> {
    let link = link.filter(|text| !text.is_empty());
    let result = link.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(result);
    Ok(1)
}
