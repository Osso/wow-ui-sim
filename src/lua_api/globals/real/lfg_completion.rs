//! Received LFG completion rewards, independent of the prospective dungeon reward cache.
//!
//! INFERRED from AlertFrames.lua:747–777 and IslandsPartyPoseUI.lua:4–36.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaApiMut, LuaResult, Val, runtime_error, vm::state::LuaState};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Completion {
    name: String,
    type_id: u32,
    subtype_id: u32,
    icon: u32,
    money_base: u32,
    money_var: u32,
    experience_base: u32,
    experience_var: u32,
    num_strangers: u32,
    rewards: Vec<Reward>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Reward {
    texture: u32,
    quantity: u32,
    is_bonus: bool,
    bonus_quantity: u32,
    name: String,
    quality: u32,
    id: u32,
    object_type: String,
    link: String,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGCompletionReward", completion)?;
    LuaApiMut::register_function(lua, "GetLFGCompletionRewardItem", reward_item)?;
    LuaApiMut::register_function(lua, "GetLFGCompletionRewardItemLink", reward_link)?;
    LuaApiMut::register_function(lua, "GetLFGBootProposal", boot_proposal)?;
    LuaApiMut::register_function(lua, "SetLFGBootVote", set_boot_vote)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLfgCompletionReward", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let update: Option<Completion> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetLfgCompletionReward: {error}")))?;
    if let Some(ref completion) = update {
        if completion
            .rewards
            .iter()
            .any(|r| !matches!(r.object_type.as_str(), "item" | "currency"))
        {
            return Err(runtime_error(
                "SetLfgCompletionReward: expected item or currency reward",
            ));
        }
    }
    borrow_state_mut(state)?.lfg_completion = update;
    Ok(0)
}

fn completion(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.lfg_completion.clone();
    let Some(value) = value else { return Ok(0) };
    let name = create_string(state, &value.name);
    state.push(name);
    for number in [
        value.type_id,
        value.subtype_id,
        value.icon,
        value.money_base,
        value.money_var,
        value.experience_base,
        value.experience_var,
        value.num_strangers,
    ] {
        state.push(Val::Num(f64::from(number)));
    }
    state.push(Val::Num(value.rewards.len() as f64));
    Ok(10)
}

fn selected_reward(state: &LuaState) -> LuaResult<Option<Reward>> {
    let index = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    Ok(index.checked_sub(1).and_then(|index| {
        sim.lfg_completion
            .as_ref()?
            .rewards
            .get(index as usize)
            .cloned()
    }))
}

fn reward_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(reward) = selected_reward(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(reward.texture)));
    state.push(Val::Num(f64::from(reward.quantity)));
    state.push(Val::Bool(reward.is_bonus));
    state.push(Val::Num(f64::from(reward.bonus_quantity)));
    let name = create_string(state, &reward.name);
    state.push(name);
    state.push(Val::Num(f64::from(reward.quality)));
    state.push(Val::Num(f64::from(reward.id)));
    let kind = create_string(state, &reward.object_type);
    state.push(kind);
    Ok(8)
}

fn reward_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(reward) = selected_reward(state)? else {
        return Ok(0);
    };
    let link = create_string(state, &reward.link);
    state.push(link);
    Ok(1)
}

// INFERRED from LFDFrame.lua:64–76; the active vote is a received proposal.
fn boot_proposal(state: &mut LuaState) -> LuaResult<u32> {
    let proposal = borrow_state(state)?.lfg_boot_proposal.clone();
    let Some(proposal) = proposal else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    state.push(Val::Bool(true));
    state.push(Val::Bool(proposal.vote.is_some()));
    state.push(proposal.vote.map_or(Val::Nil, Val::Bool));
    let target = create_string(state, &proposal.target);
    state.push(target);
    state.push(Val::Num(f64::from(proposal.total_votes)));
    state.push(Val::Num(f64::from(proposal.boot_votes)));
    state.push(Val::Num(proposal.time_left));
    let reason = create_string(state, &proposal.reason);
    state.push(reason);
    Ok(8)
}

fn set_boot_vote(state: &mut LuaState) -> LuaResult<u32> {
    let vote = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(proposal) = sim.lfg_boot_proposal.as_mut() else {
        return Ok(0);
    };
    if proposal.vote.is_some() || proposal.time_left <= 0.0 {
        return Ok(0);
    }
    proposal.vote = Some(vote);
    proposal.total_votes += 1;
    if vote {
        proposal.boot_votes += 1;
    }
    drop(sim);
    crate::lua_api::script_helpers::fire_named_event_state(state, "LFG_BOOT_PROPOSAL_UPDATE", &[]);
    Ok(0)
}
