use rilua::LuaApiMut;
use sim_quests::lua_api::globals::quest_surface::register::CLASSIC_DIALOG_GLOBALS;
use sim_quests::lua_api::globals::quest_surface::register::LIVE_QUEST_GLOBALS;
use sim_quests::lua_api::globals::quest_surface::register::POPUP_GLOBALS;
use sim_quests::lua_api::globals::quest_surface::register::register_all_of;
use sim_quests::lua_api::globals::quest_surface::register::register_classic_globals;
pub use sim_quests::lua_api::globals::quest_surface::register::register_quest_classification_handler;
pub use sim_quests::lua_api::globals::quest_surface::register::register_quest_info_handlers;
pub use sim_quests::lua_api::globals::quest_surface::register::register_task_quest_handlers;

use super::SurfaceFn;
use super::handlers::*;
use super::legacy_globals::*;
use super::task_quest::*;
use crate::c_api::c_quest_log::details;
use crate::lua_api::globals::missing_surface::get_num_quest_log_entries;

pub const GLOBAL_QUEST_FUNCTIONS: &[(&str, SurfaceFn)] = &[
    #[cfg(not(classic_client_api))]
    ("AddQuestWatch", noop),
    #[cfg(not(classic_client_api))]
    ("CollapseQuestHeader", noop),
    #[cfg(not(classic_client_api))]
    ("ExpandQuestHeader", noop),
    ("GetNumQuestLeaderBoards", get_num_quest_leaderboards),
    ("CanAbandonQuest", can_abandon_quest),
    ("GetAbandonQuestItems", get_abandon_quest_items),
    ("GetAbandonQuestName", get_abandon_quest_name),
    ("GetQuestLogIndexByID", get_quest_log_index_by_id),
    // The Classic `WatchFrame.lua` passes a quest log index.
    #[cfg(classic_client_api)]
    ("GetQuestLogIsAutoComplete", get_quest_log_is_auto_complete),
    ("GetQuestLogPushable", get_quest_log_pushable),
    #[cfg(not(feature = "client-wrath"))]
    ("GetQuestLogQuestType", get_quest_log_quest_type),
    ("GetQuestLogRequiredMoney", get_quest_log_required_money),
    ("GetQuestLogSelection", get_quest_log_selection),
    ("GetQuestLogSelectedID", get_quest_log_selected_id),
    ("GetQuestLogTitle", get_quest_log_title),
    ("GetQuestUiMapID", get_quest_ui_map_id),
    ("GetNumQuestLogEntries", get_num_quest_log_entries),
    ("GetQuestLink", get_quest_link),
    ("GetQuestLogLeaderBoard", get_quest_log_leaderboard),
    // Retail QuestBlobDataProvider.lua:219. INFERRED: the area of a quest has all its objectives
    // in the order of the log.
    #[cfg(modern_retail_api)]
    ("GetQuestPOILeaderBoard", get_quest_log_leaderboard),
    ("GetQuestLogQuestText", get_quest_log_quest_text),
    #[cfg(modern_retail_api)]
    (
        "GetQuestLogTimeLeft",
        crate::c_api::c_quest_log::legacy_quest_log_time_left,
    ),
    #[cfg(not(feature = "client-wowforever"))]
    ("GetQuestIndexForWatch", get_quest_index_for_watch),
    #[cfg(not(feature = "client-wowforever"))]
    ("GetQuestSortIndex", get_quest_sort_index),
    #[cfg(not(feature = "client-wowforever"))]
    ("GetQuestWatchIndex", get_quest_watch_index),
    #[cfg(not(feature = "client-wowforever"))]
    ("GetNumQuestWatches", get_num_quest_watches),
    ("GetNumQuestLogRewards", get_num_quest_log_rewards),
    ("GetQuestLogRewardInfo", get_quest_log_reward_info),
    ("GetQuestLogRewardArtifactXP", return_zero),
    // Mainline/QuestInfo.lua: Retail 634, PTR and Forever 640.
    #[cfg(modern_retail_api)]
    (
        "ProcessQuestLogRewardFactions",
        super::reward_factions::prepare_selected_reward_factions,
    ),
    #[cfg(modern_retail_api)]
    (
        "GetNumQuestLogRewardFactions",
        super::reward_factions::get_num_quest_log_reward_factions,
    ),
    #[cfg(modern_retail_api)]
    (
        "GetQuestLogRewardFactionInfo",
        super::reward_factions::get_reward_faction_info,
    ),
    #[cfg(modern_retail_api)]
    (
        "GetDailyQuestsCompleted",
        super::reward_factions::get_daily_quests_completed,
    ),
    ("QuestHasPOIInfo", return_false),
    ("GetNumQuestRewards", get_num_quest_rewards),
    ("GetQuestItemInfo", get_quest_item_info),
    ("GetGreetingText", get_greeting_text),
    ("GetNumActiveQuests", get_num_active_quests),
    ("GetNumAvailableQuests", get_num_available_quests),
    ("GetActiveTitle", get_active_title),
    ("GetActiveQuestID", get_active_quest_id),
    ("IsActiveQuestTrivial", is_active_quest_trivial),
    ("GetAvailableTitle", get_available_title),
    ("GetAvailableQuestInfo", get_available_quest_info),
    ("SelectActiveQuest", select_active_quest),
    ("SelectAvailableQuest", select_available_quest),
    ("GetQuestID", get_quest_id),
    ("GetTitleText", get_title_text),
    ("GetQuestText", get_quest_text),
    ("GetObjectiveText", get_objective_text),
    ("GetRewardArtifactXP", return_zero),
    (
        "GetSuggestedGroupSize",
        details::dialog_suggested_group_size,
    ),
    ("GetQuestPOIBlobCount", get_quest_poi_blob_count),
    ("HaveQuestData", have_quest_data),
    (
        "HaveQuestRewardData",
        crate::c_api::task_quest::have_reward_data,
    ),
    ("IsCurrentQuestFailed", is_current_quest_failed),
    ("IsQuestComplete", is_quest_complete),
    #[cfg(not(feature = "client-wowforever"))]
    ("IsQuestWatched", is_quest_watched),
    ("IsQuestSequenced", details::is_sequenced),
    ("IsUnitOnQuest", is_unit_on_quest),
    // Wrath registers its own two map quest functions (`wrath_globals/world_trade.rs`).
    #[cfg(not(feature = "client-wrath"))]
    (
        "QuestPOIGetQuestIDByVisibleIndex",
        quest_poi_get_quest_id_by_visible_index,
    ),
    #[cfg(not(classic_client_api))]
    ("RemoveQuestWatch", noop),
    ("SelectQuestLogEntry", select_quest_log_entry),
    ("GetQuestLogCompletionText", details::completion_text),
    ("GetQuestLogCriteriaSpell", get_quest_log_criteria_spell),
    ("GetQuestProgressBarPercent", get_quest_progress_bar_percent),
    ("GetCriteriaSpell", get_criteria_spell),
    #[cfg(not(feature = "client-wrath"))]
    ("QuestMapUpdateAllQuests", quest_map_update_all_quests),
    (
        "QuestMapFrame_GetFocusedQuestID",
        quest_map_frame_get_focused_quest_id,
    ),
    (
        "GetQuestLogSpecialItemInfo",
        get_quest_log_special_item_info,
    ),
    #[cfg(not(feature = "client-wrath"))]
    ("UseQuestLogSpecialItem", use_quest_log_special_item),
    #[cfg(not(feature = "client-wrath"))]
    (
        "IsQuestLogSpecialItemInRange",
        is_quest_log_special_item_in_range,
    ),
    #[cfg(any(modern_retail_api, classic_client_api))]
    (
        "GetQuestLogSpecialItemCooldown",
        get_quest_log_special_item_cooldown,
    ),
    ("SortQuestWatches", noop),
    ("SortQuestSortTypes", noop),
    ("SortQuests", noop),
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_all_of(lua, GLOBAL_QUEST_FUNCTIONS)?;
    #[cfg(modern_retail_api)]
    register_all_of(lua, super::old_quest_queries::GLOBALS)?;
    register_classic_globals(lua)?;
    if crate::c_api::quest_objectives::AUTO_QUEST_POPUPS_ENABLED {
        for (name, func) in POPUP_GLOBALS {
            LuaApiMut::register_function(lua, name, *func)?;
        }
    }
    if crate::c_api::quest_objectives::ENABLED {
        for (name, func) in LIVE_QUEST_GLOBALS {
            LuaApiMut::register_function(lua, name, *func)?;
        }
    } else if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        for (name, func) in CLASSIC_DIALOG_GLOBALS {
            LuaApiMut::register_function(lua, name, *func)?;
        }
    }
    let state = lua.state_mut();
    register_quest_info_handlers(state)?;
    register_task_quest_handlers(state)?;
    register_quest_classification_handler(state)?;
    Ok(())
}
