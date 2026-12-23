//! Quest log, unit menus, social, LFD, LFR and PvP.

use super::quest_actions as actions;
use super::quest_log as log;
use super::quest_rewards as rewards;
use super::quest_timers as timers;
use super::{Aliases, Functions};

pub(super) const FUNCTIONS: Functions = &[
    ("CollapseQuestHeader", log::collapse_quest_header),
    ("DeclineQuest", actions::decline_quest),
    ("ExpandQuestHeader", log::expand_quest_header),
    ("GetNumQuestLogChoices", rewards::get_num_quest_log_choices),
    ("GetNumQuestLogEntries", log::get_num_quest_log_entries),
    ("GetQuestIndexForTimer", timers::get_quest_index_for_timer),
    ("GetQuestItemLink", rewards::get_quest_item_link),
    ("GetQuestLink", log::get_quest_link),
    ("GetQuestLogChoiceInfo", rewards::get_quest_log_choice_info),
    ("GetQuestLogIndexByID", log::get_quest_log_index_by_id),
    ("GetQuestLogItemLink", rewards::get_quest_log_item_link),
    ("GetQuestLogPushable", actions::get_quest_log_pushable),
    (
        "GetQuestLogRewardMoney",
        rewards::get_quest_log_reward_money,
    ),
    ("GetQuestLogSelection", log::get_quest_log_selection),
    ("GetQuestLogTimeLeft", timers::get_quest_log_time_left),
    ("GetQuestLogTitle", log::get_quest_log_title),
    ("GetQuestSortIndex", log::get_quest_sort_index),
    ("GetQuestTimers", timers::get_quest_timers),
    ("GetQuestWatchIndex", actions::get_quest_watch_index),
    (
        "GetQuestWorldMapAreaID",
        actions::get_quest_world_map_area_id,
    ),
    ("GetRewardMoney", rewards::get_reward_money),
    ("IsUnitOnQuest", log::is_unit_on_quest),
    ("QuestLogPushQuest", actions::quest_log_push_quest),
    ("SelectQuestLogEntry", log::select_quest_log_entry),
    ("ShiftQuestWatches", actions::shift_quest_watches),
];

pub(super) const ALIASES: Aliases = &[];
