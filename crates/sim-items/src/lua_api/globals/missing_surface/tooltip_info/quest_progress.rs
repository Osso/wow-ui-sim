//! Tooltip of `C_TooltipInfo.GetQuestPartyProgress` from the quest log and the party
//! (clean room answer 681-8; docs/specs/tooltip-r7-getters.md).

use super::{append_line, compose_tooltip, global_text};
use crate::lua_api::SimState;
use crate::lua_api::global_colors::client_color_rgb;
use crate::lua_api::globals::quest_surface::quest_title_for_id;
use crate::lua_api::methods::{borrow_state, create_string, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::quest_objectives::{QuestObjective, objectives_for_quest};
use sim_base::c_api::quest_readiness::is_ready;
use sim_base::lua_api::globals::missing_surface::tooltip_info::unit::active_party_member;

const TOOLTIP_TYPE: f64 = 24.0;
const LINE_TYPE_OBJECTIVE: f64 = 8.0;
const LINE_TYPE_TITLE: f64 = 17.0;
const LINE_TYPE_PLAYER: f64 = 18.0;
const PARTY_UNITS: [&str; 4] = ["party1", "party2", "party3", "party4"];

enum Progress {
    OnQuest,
    ReadyForTurnIn,
    NotOnQuest,
    Objectives(Vec<(QuestObjective, Option<f64>)>),
}

struct Participant {
    name: String,
    guid: String,
    progress: Progress,
}

pub struct QuestProgressQuery {
    pub quest_id: i32,
    pub omit_title: bool,
    pub ignore_active_player: bool,
}

/// No tooltip for an unknown quest, or while no participant is on the quest (INFERRED).
pub fn quest_progress_tooltip(
    state: &mut LuaState,
    query: &QuestProgressQuery,
) -> LuaResult<Option<Val>> {
    let Some(title) = quest_title_for_id(state, query.quest_id)? else {
        return Ok(None);
    };
    let (participants, grouped) = {
        let sim = borrow_state(state)?;
        (participants(&sim, query), sim.party_group_active)
    };
    if participants
        .iter()
        .all(|participant| matches!(participant.progress, Progress::NotOnQuest))
    {
        return Ok(None);
    }
    let quest_id = f64::from(query.quest_id);
    let tooltip = compose_tooltip(state, TOOLTIP_TYPE, Some(quest_id));
    let normal = client_color_rgb(state, "NORMAL_FONT_COLOR");
    if !query.omit_title {
        let line = append_line(state, tooltip, LINE_TYPE_TITLE, &title, normal);
        table_set(state, line, "id", Val::Num(quest_id));
    }
    for participant in &participants {
        if grouped {
            let line = append_line(state, tooltip, LINE_TYPE_PLAYER, &participant.name, normal);
            let guid = create_string(state, &participant.guid);
            table_set(state, line, "guid", guid);
        }
        append_progress(state, tooltip, &participant.progress)?;
    }
    Ok(Some(tooltip))
}

fn participants(sim: &SimState, query: &QuestProgressQuery) -> Vec<Participant> {
    let player = (!query.ignore_active_player).then(|| Participant {
        name: sim.player.name.clone(),
        guid: sim.player.guid.clone(),
        progress: player_progress(sim, query.quest_id),
    });
    let members = PARTY_UNITS
        .iter()
        .filter_map(|unit| active_party_member(sim, unit))
        .map(|member| Participant {
            name: member.name.clone(),
            guid: member.guid.clone(),
            progress: member_progress(sim, &member.guid, query.quest_id),
        });
    player.into_iter().chain(members).collect()
}

fn player_progress(sim: &SimState, quest_id: i32) -> Progress {
    let log = &sim.quest_log_entries;
    if !log.entries.iter().any(|entry| entry.quest_id == quest_id) {
        return Progress::NotOnQuest;
    }
    if is_ready(sim, quest_id) {
        return Progress::ReadyForTurnIn;
    }
    let objectives = objectives_for_quest(log, quest_id);
    if objectives.is_empty() {
        return Progress::OnQuest;
    }
    let percentage = log
        .objective_progress
        .get(&quest_id)
        .and_then(|progress| progress.percentage);
    let rows = objectives.iter().map(|objective| {
        let has_bar = objective.objective_type == "progressbar";
        (objective.clone(), percentage.filter(|_| has_bar))
    });
    Progress::Objectives(rows.collect())
}

/// The state has the quests of a member, but not the values of the objectives.
fn member_progress(sim: &SimState, guid: &str, quest_id: i32) -> Progress {
    let quests = sim.quest_log_entries.party_quest_ids.get(guid);
    if quests.is_some_and(|quests| quests.contains(&quest_id)) {
        Progress::OnQuest
    } else {
        Progress::NotOnQuest
    }
}

fn append_progress(state: &mut LuaState, tooltip: Val, progress: &Progress) -> LuaResult<()> {
    let (key, completed) = match progress {
        Progress::OnQuest => ("QUEST_PROGRESS_TOOLTIP_QUEST_ON_QUEST", false),
        Progress::ReadyForTurnIn => ("QUEST_PROGRESS_TOOLTIP_QUEST_READY_FOR_TURN_IN", true),
        Progress::NotOnQuest => ("QUEST_PROGRESS_TOOLTIP_NOT_ON_QUEST", false),
        Progress::Objectives(rows) => {
            for (objective, percent) in rows {
                append_objective(state, tooltip, objective, *percent);
            }
            return Ok(());
        }
    };
    let text = required_global_text(state, key)?;
    let color = client_color_rgb(state, "HIGHLIGHT_FONT_COLOR");
    let line = append_line(state, tooltip, LINE_TYPE_OBJECTIVE, &text, color);
    table_set(state, line, "completed", Val::Bool(completed));
    Ok(())
}

fn append_objective(
    state: &mut LuaState,
    tooltip: Val,
    objective: &QuestObjective,
    percent: Option<f64>,
) {
    let color = if objective.finished {
        "INACTIVE_COLOR"
    } else {
        "HIGHLIGHT_FONT_COLOR"
    };
    let color = client_color_rgb(state, color);
    let line = append_line(state, tooltip, LINE_TYPE_OBJECTIVE, &objective.text, color);
    table_set(state, line, "wrapText", Val::Bool(true));
    table_set(state, line, "completed", Val::Bool(objective.finished));
    let numbers = [
        ("numRequired", Some(f64::from(objective.num_required))),
        ("numFulfilled", Some(f64::from(objective.num_fulfilled))),
        ("progressBarPercent", percent),
    ];
    for (key, value) in numbers {
        if let Some(value) = value {
            table_set(state, line, key, Val::Num(value));
        }
    }
}

fn required_global_text(state: &mut LuaState, key: &str) -> LuaResult<String> {
    global_text(state, key).ok_or_else(|| rilua::runtime_error(format!("Missing {key} string")))
}
