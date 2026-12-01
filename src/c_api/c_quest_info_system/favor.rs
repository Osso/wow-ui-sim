use std::collections::HashMap;

use rilua::table_security::unwrap_secret;
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val};

use super::validate_quest_id;

/// Exact host-declared amounts; no cap arithmetic or synthetic reward values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuestRewardFavor {
    pub amount: f64,
    pub cycle_capped_amount: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestFavorState {
    pub rewards: HashMap<u32, QuestRewardFavor>,
    /// INFERRED explicit nil-query context; never consult selected_quest_log_id.
    pub context_quest_id: Option<u32>,
}

pub(super) fn get_quest_log_reward_favor(state: &mut LuaState) -> LuaResult<u32> {
    let (quest_id, clamp) = read_favor_arguments(state)?;
    let amount = read_favor_amount(state, quest_id, clamp)?;
    state.push(Val::Num(amount));
    Ok(1)
}

/// AllowedWhenUntainted: authenticate every supplied argument before validation.
fn read_favor_arguments(state: &LuaState) -> LuaResult<(Option<u32>, bool)> {
    let quest = unwrap_secret(state, stack_val(state, 1))?;
    let clamp = unwrap_secret(state, stack_val(state, 2))?;
    // INFERRED public extras are ignored, but cannot bypass the secret policy.
    for value in state.stack.iter().take(state.top).skip(state.base + 2) {
        unwrap_secret(state, *value)?;
    }
    let quest_id = validate_quest_id(quest, "C_QuestInfoSystem.GetQuestLogRewardFavor")?;
    let clamp = match clamp {
        Val::Nil => false, // INFERRED omitted/nil clamp selects the raw host amount.
        Val::Bool(clamp) => clamp,
        _ => {
            return Err(runtime_error(
                "C_QuestInfoSystem.GetQuestLogRewardFavor: clampFavorToCycleCap must be boolean or nil",
            ));
        }
    };
    Ok((quest_id, clamp))
}

fn read_favor_amount(state: &LuaState, quest_id: Option<u32>, clamp: bool) -> LuaResult<f64> {
    let sim = borrow_state(state)?;
    let favor = favor_state(&sim);
    // INFERRED nil uses only this explicit host context, not selected quest state.
    // INFERRED miss: a quest with no host favor record rewards no favor.
    let reward = quest_id
        .or(favor.context_quest_id)
        .and_then(|quest_id| favor.rewards.get(&quest_id));
    Ok(match reward {
        Some(reward) if clamp => reward.cycle_capped_amount,
        Some(reward) => reward.amount,
        None => 0.0,
    })
}

pub(super) fn supply_quest_reward_favor(state: &mut LuaState) -> LuaResult<u32> {
    const NAME: &str = "A_Admin.SetQuestRewardFavor";
    let quest = validate_quest_id(stack_val(state, 1), NAME)?
        .ok_or_else(|| runtime_error("SetQuestRewardFavor requires a quest ID"))?;
    let amount = f64::from_stack(state, 2)?;
    let cycle_capped_amount = f64::from_stack(state, 3)?;
    if ![amount, cycle_capped_amount]
        .iter()
        .all(|n| n.is_finite() && *n >= 0.0)
    {
        return Err(runtime_error(
            "SetQuestRewardFavor requires finite nonnegative amounts",
        ));
    }
    let reward = QuestRewardFavor {
        amount,
        cycle_capped_amount,
    };
    let mut sim = borrow_state_mut(state)?;
    favor_state_mut(&mut sim).rewards.insert(quest, reward);
    Ok(0)
}

fn favor_state(sim: &SimState) -> &QuestFavorState {
    #[cfg(feature = "client-wowforever")]
    return &sim.quest_log_entries.quest_favor;
    #[cfg(not(feature = "client-wowforever"))]
    return &sim.quest_favor;
}

fn favor_state_mut(sim: &mut SimState) -> &mut QuestFavorState {
    #[cfg(feature = "client-wowforever")]
    return &mut sim.quest_log_entries.quest_favor;
    #[cfg(not(feature = "client-wowforever"))]
    return &mut sim.quest_favor;
}
