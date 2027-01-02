//! Supplied objective snapshots. Catalogs bootstrap state; queries never reread them.

use std::collections::HashMap;

use crate::lua_api::sim_substates::QuestLogState;

#[derive(Debug, Clone, PartialEq)]
pub struct QuestObjective {
    pub text: String,
    pub objective_type: String,
    pub finished: bool,
    pub num_fulfilled: i32,
    pub num_required: i32,
    pub criteria_id: Option<i32>,
    /// The quest is complete without it.
    pub optional: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestObjectiveProgress {
    pub objectives: Vec<QuestObjective>,
    pub percentage: Option<f64>,
    /// Bootstrap cardinality only when catalog rows are unknown. Supply clears it.
    pub declared_objective_count: Option<i32>,
}

/// Supplied item row for the original quest-giver progress panel.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestProgressItem {
    pub name: String,
    pub texture: String,
    pub required_amount: i32,
    /// INFERRED from QuestFrame.lua:252; zero from IsQuestItemHidden shows the row.
    pub hidden: bool,
    /// Supplied required item ID; absent when the scenario does not name one.
    pub item_id: Option<u32>,
}

/// Supplied currency row for the original quest-giver progress panel.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestProgressCurrency {
    pub currency_id: i32,
    pub name: String,
    pub texture: i32,
    pub quality: i32,
    pub required_amount: i32,
}

/// Inputs read by Blizzard's original quest-giver progress and turn-in panels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestProgressRequirements {
    pub money: i32,
    pub hide_required_items: bool,
    pub items: Vec<QuestProgressItem>,
    pub currencies: Vec<QuestProgressCurrency>,
    pub text: String,
    pub portrait_display_id: i32,
    pub portrait_name: String,
    pub portrait_text: String,
}

pub fn requirements_for_active_dialog(
    sim: &crate::lua_api::SimState,
) -> Option<&QuestProgressRequirements> {
    let (quest_id, _) = sim.quest_log_entries.readiness.dialog?;
    let selected = sim
        .selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok());
    if selected != Some(quest_id)
        || !crate::c_api::quest_readiness::has_active_npc_quest(sim, quest_id)
    {
        return None;
    }
    sim.quest_log_entries.progress_requirements.get(&quest_id)
}

pub fn progress_requirements_for_active_dialog(
    sim: &crate::lua_api::SimState,
) -> Option<&QuestProgressRequirements> {
    let (_, phase) = sim.quest_log_entries.readiness.dialog?;
    if phase != crate::c_api::quest_readiness::QuestDialogPhase::Progress {
        return None;
    }
    requirements_for_active_dialog(sim)
}

/// The row of the open progress dialog at a one-based index.
pub fn required_item(sim: &crate::lua_api::SimState, index: usize) -> Option<&QuestProgressItem> {
    let items = &progress_requirements_for_active_dialog(sim)?.items;
    items.get(index.checked_sub(1)?)
}

pub fn objectives_for_quest(log: &QuestLogState, quest_id: i32) -> &[QuestObjective] {
    log.objective_progress
        .get(&quest_id)
        .map(|progress| progress.objectives.as_slice())
        .unwrap_or_default()
}

pub fn objective_count(log: &QuestLogState, quest_id: i32) -> i32 {
    log.objective_progress
        .get(&quest_id)
        .map(|progress| {
            progress
                .declared_objective_count
                .unwrap_or(progress.objectives.len() as i32)
        })
        .unwrap_or(0)
}

pub(crate) fn seeded_progress() -> HashMap<i32, QuestObjectiveProgress> {
    use crate::lua_api::globals::quest_surface::data::{AUTHORED_QUESTS, WORLD_QUESTS};
    let ordinary = AUTHORED_QUESTS.iter().map(seed_ordinary_progress);
    let world = WORLD_QUESTS.iter().map(|quest| {
        (
            quest.quest_id,
            QuestObjectiveProgress {
                declared_objective_count: Some(quest.num_objectives),
                ..Default::default()
            },
        )
    });
    ordinary.chain(world).collect()
}

fn seed_ordinary_progress(
    quest: &crate::lua_api::globals::quest_surface::data::AuthoredQuest,
) -> (i32, QuestObjectiveProgress) {
    let progress = QuestObjectiveProgress {
        objectives: quest.objectives.iter().map(seed_objective).collect(),
        ..Default::default()
    };
    (quest.quest_id, progress)
}

fn seed_objective(
    objective: &crate::lua_api::globals::quest_surface::data::Objective,
) -> QuestObjective {
    QuestObjective {
        text: objective.text.into(),
        objective_type: objective.obj_type.into(),
        finished: objective.finished,
        num_fulfilled: objective.num_fulfilled,
        num_required: objective.num_required,
        criteria_id: None,
        optional: false,
    }
}
