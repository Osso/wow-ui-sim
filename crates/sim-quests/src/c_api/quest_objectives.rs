use crate::lua_api::sim_substates::QuestLogState;
pub use sim_base::c_api::quest_objectives::QuestObjective;
pub use sim_base::c_api::quest_objectives::QuestObjectiveProgress;
pub use sim_base::c_api::quest_objectives::QuestProgressCurrency;
pub use sim_base::c_api::quest_objectives::QuestProgressItem;
pub use sim_base::c_api::quest_objectives::QuestProgressRequirements;
pub use sim_base::c_api::quest_objectives::objective_count;
pub use sim_base::c_api::quest_objectives::objectives_for_quest;
pub use sim_base::c_api::quest_objectives::progress_requirements_for_active_dialog;
pub use sim_base::c_api::quest_objectives::required_item;
pub use sim_base::c_api::quest_objectives::requirements_for_active_dialog;

pub mod queries;
pub(crate) use queries::{
    get_item_drop, get_item_drop_count, get_legacy_leaderboard, get_legacy_objective_count,
    get_legacy_quest_text, get_percentage, read_selected_objective_text, register,
};

pub const ENABLED: bool = cfg!(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever"
));

pub const AUTO_QUEST_POPUPS_ENABLED: bool = cfg!(not(feature = "client-wrath"));

pub fn valid_progress_requirements(requirements: &QuestProgressRequirements) -> bool {
    let valid_dialog = requirements.money >= 0 && requirements.portrait_display_id >= 0;
    let valid_items = requirements
        .items
        .iter()
        .all(|item| item.required_amount > 0 && item.item_id != Some(0));
    let valid_currencies = requirements.currencies.iter().all(|currency| {
        let valid_identity = currency.currency_id > 0 && currency.texture > 0;
        let valid_details = currency.quality >= 0 && currency.required_amount > 0;
        valid_identity && valid_details
    });
    valid_dialog && valid_items && valid_currencies
}

pub fn commit_progress_requirements(
    log: &mut QuestLogState,
    quest_id: i32,
    requirements: QuestProgressRequirements,
) -> bool {
    let active = quest_id > 0 && log.entries.iter().any(|entry| entry.quest_id == quest_id);
    if !active || !valid_progress_requirements(&requirements) {
        return false;
    }
    if log.progress_requirements.get(&quest_id) == Some(&requirements) {
        return false;
    }
    log.progress_requirements.insert(quest_id, requirements);
    true
}

pub fn valid_progress(progress: &QuestObjectiveProgress) -> bool {
    let valid_percentage = progress
        .percentage
        .is_none_or(|value| value.is_finite() && (0.0..=100.0).contains(&value));
    let valid_objectives = progress.objectives.iter().all(|objective| {
        let valid_counts = objective.num_fulfilled >= 0 && objective.num_required >= 0;
        let valid_criteria = objective.criteria_id.is_none_or(|id| id > 0);
        valid_counts && valid_criteria
    });
    valid_percentage && valid_objectives
}

/// Authored mutation only. Caller commits other projections before dispatching.
pub fn commit_objective_progress(
    log: &mut QuestLogState,
    quest_id: i32,
    mut progress: QuestObjectiveProgress,
) -> bool {
    let active = quest_id > 0 && log.entries.iter().any(|entry| entry.quest_id == quest_id);
    if !active || !valid_progress(&progress) {
        return false;
    }
    progress.declared_objective_count = None;
    if log.objective_progress.get(&quest_id) == Some(&progress) {
        return false;
    }
    log.objective_progress.insert(quest_id, progress);
    true
}

pub(crate) fn changed_criteria(
    previous: Option<&QuestObjectiveProgress>,
    progress: &QuestObjectiveProgress,
) -> Vec<QuestObjective> {
    progress
        .objectives
        .iter()
        .filter(|objective| {
            let Some(id) = objective.criteria_id else {
                return false;
            };
            let old = previous.and_then(|snapshot| {
                snapshot
                    .objectives
                    .iter()
                    .find(|row| row.criteria_id == Some(id))
            });
            old != Some(*objective)
        })
        .cloned()
        .collect()
}
