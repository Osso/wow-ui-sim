//! Host-supplied quest observation; no unsupplied native policy is inferred.
use super::{borrow_state_mut, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct QuestObservation {
    content_push_quest_ids: BTreeSet<u32>,
    completion_toast_quest_ids: BTreeSet<u32>,
    invasion_quest_ids: BTreeSet<u32>,
    recently_replayed_quest_ids: BTreeSet<u32>,
    active_quest_units: BTreeSet<String>,
    normal_sort_campaign_ids: BTreeSet<u32>,
    delve_reward_eligible_units: BTreeSet<String>,
    pending_contribution_ids: BTreeSet<u32>,
    contributions_awaiting_reward_data: BTreeSet<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .quest_observation = readings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_questlog(state)?;
    register_methods(
        state,
        "C_QuestInfoSystem",
        &[("GetQuestShouldToastCompletion", completion_toast)],
    )?;
    register_campaigninfo(state)?;
    register_delvesui(state)?;
    register_contributioncollector(state)?;
    Ok(())
}

fn register_questlog(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_QuestLog",
        &[
            // Retail QuestLogDocumentation.lua:912; Forever QuestLogDocumentation.lua:945.
            ("IsQuestFromContentPush", content_push_quest_ids),
            // Retail QuestLogDocumentation.lua:927; Forever QuestLogDocumentation.lua:960.
            ("IsQuestInvasion", invasion_quest_ids),
            // Retail QuestLogDocumentation.lua:957; Forever QuestLogDocumentation.lua:990.
            ("IsQuestReplayedRecently", recently_replayed_quest_ids),
            // Retail QuestLogDocumentation.lua:1253; Forever QuestLogDocumentation.lua:1286.
            ("UnitIsRelatedToActiveQuest", active_quest_units),
        ],
    )
}

fn register_campaigninfo(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CampaignInfo",
        &[
            // Retail WarCampaignDocumentation.lua:139; Forever WarCampaignDocumentation.lua:139.
            ("SortAsNormalQuest", normal_sort_campaign_ids),
        ],
    )
}

fn register_delvesui(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_DelvesUI",
        &[
            // Retail DelvesUIDocumentation.lua:415; Forever DelvesUIDocumentation.lua:415.
            (
                "IsEligibleForActiveDelveRewards",
                delve_reward_eligible_units,
            ),
        ],
    )
}

fn register_contributioncollector(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ContributionCollector",
        &[
            // Retail ContributionCollectorDocumentation.lua:236; Forever ContributionCollectorDocumentation.lua:236.
            ("HasPendingContribution", pending_contribution_ids),
            // Retail ContributionCollectorDocumentation.lua:251; Forever ContributionCollectorDocumentation.lua:251.
            (
                "IsAwaitingRewardQuestData",
                contributions_awaiting_reward_data,
            ),
        ],
    )
}

fn content_push_quest_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.quest_observation.content_push_quest_ids.contains(&key))
    })
}

fn invasion_quest_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.quest_observation.invasion_quest_ids.contains(&key))
    })
}

fn recently_replayed_quest_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.quest_observation
                .recently_replayed_quest_ids
                .contains(&key),
        )
    })
}

fn active_quest_units(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.quest_observation.active_quest_units.contains(&key))
    })
}

fn normal_sort_campaign_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.quest_observation.normal_sort_campaign_ids.contains(&key))
    })
}

fn delve_reward_eligible_units(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.quest_observation
                .delve_reward_eligible_units
                .contains(&key),
        )
    })
}

fn pending_contribution_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(o.quest_observation.pending_contribution_ids.contains(&key))
    })
}

fn contributions_awaiting_reward_data(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.quest_observation
                .contributions_awaiting_reward_data
                .contains(&key),
        )
    })
}

fn completion_toast(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(id.is_some_and(|id| o.quest_observation.completion_toast_quest_ids.contains(&id)))
    })
}
