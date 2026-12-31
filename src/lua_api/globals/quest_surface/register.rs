//! Method-table constants and namespace registration for the quest surface.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

use super::SurfaceFn;
use super::handlers::*;
use super::legacy_globals::*;
use super::task_quest::*;
use crate::lua_api::globals::missing_surface::get_num_quest_log_entries;
use crate::lua_api::globals::real::quest_dialog::*;

pub const QUEST_LOG_METHODS: &[(&str, SurfaceFn)] = &[
    ("GetNumQuestLogEntries", get_num_quest_log_entries),
    ("GetQuestIDForLogIndex", get_quest_id_for_log_index),
    ("GetLogIndexForQuestID", get_log_index_for_quest_id),
    ("GetTitleForQuestID", get_title_for_quest_id),
    // Forever has no legacy watch handlers; c_quest_log_watches registers its modeled methods.
    #[cfg(not(feature = "client-wowforever"))]
    ("GetNumQuestWatches", get_num_quest_watches),
    #[cfg(not(feature = "client-wowforever"))]
    (
        "GetQuestIDForQuestWatchIndex",
        get_quest_id_for_quest_watch_index,
    ),
    (
        "GetNumWorldQuestWatches",
        crate::c_api::c_quest_log_watches::world_watch_count,
    ),
    (
        "GetQuestIDForWorldQuestWatchIndex",
        crate::c_api::c_quest_log_watches::world_watch_id_at_index,
    ),
    #[cfg(not(any(feature = "client-wowforever", classic_client_api)))]
    ("AddQuestWatch", noop),
    #[cfg(not(any(feature = "client-wowforever", classic_client_api)))]
    ("RemoveQuestWatch", noop),
    #[cfg(classic_client_api)]
    ("AddQuestWatch", super::classic_quest_watch::add_watch_by_id),
    #[cfg(classic_client_api)]
    (
        "RemoveQuestWatch",
        super::classic_quest_watch::remove_watch_by_id,
    ),
    ("SortQuestWatches", noop),
    ("IsQuestFlaggedCompleted", return_false),
    ("IsComplete", return_false),
    (
        "ReadyForTurnIn",
        if crate::c_api::quest_objectives::ENABLED {
            crate::c_api::quest_readiness::ready_for_turn_in
        } else {
            return_false
        },
    ),
    ("IsFailed", return_false),
    ("IsQuestDisabledForSession", return_false),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    // Camelot QuestLogDocumentation.lua:840; Retail uses supplied share flags.
    (
        "IsPushableQuest",
        crate::c_api::c_quest_log::share::is_pushable_quest,
    ),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    ("IsPushableQuest", return_false),
    ("IsRepeatableQuest", return_false),
    ("IsImportantQuest", return_false),
    ("IsMetaQuest", return_false),
    ("IsOnMap", return_false),
    ("IsOnQuest", is_on_quest),
    ("IsWorldQuest", is_world_quest_fn),
    ("IsQuestTask", is_quest_task),
    ("IsQuestBounty", return_false),
    #[cfg(classic_client_api)]
    ("GetQuestInfo", super::classic_quest_watch::quest_title),
    ("GetQuestRewardCurrencies", get_quest_reward_currencies),
    ("GetQuestTagInfo", get_quest_tag_info),
    ("GetRequiredMoney", get_required_money),
    ("GetSuggestedGroupSize", get_suggested_group_size),
    ("ShouldShowQuestRewards", should_show_quest_rewards),
    ("QuestHasWarModeBonus", return_false),
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    ("QuestCanHaveWarModeBonus", return_false),
    ("QuestHasQuestSessionBonus", return_false),
    ("GetNextWaypointText", get_next_waypoint_text),
    ("GetTimeAllowed", get_time_allowed),
    ("GetQuestDetailsTheme", return_nil),
    ("RequestLoadQuestByID", request_load_quest_by_id),
    ("SetSelectedQuest", set_selected_quest),
    ("GetSelectedQuest", get_selected_quest),
];

pub const TASK_QUEST_METHODS: &[(&str, SurfaceFn)] = &[
    ("IsActive", task_quest_is_active),
    (
        "DoesMapShowTaskQuestObjectives",
        does_map_show_task_quest_objectives,
    ),
    ("GetQuestsOnMap", build_task_quest_info),
    #[cfg(not(feature = "retail-12-0-0"))]
    ("GetQuestsForPlayerByMapID", build_task_quest_info),
    (
        "GetQuestUIWidgetSetByType",
        resolve_quest_ui_widget_set_by_type,
    ),
    ("GetQuestInfoByQuestID", task_quest_get_quest_info_by_id),
    ("GetQuestLocation", task_quest_get_quest_location),
    ("GetQuestTimeLeftMinutes", task_quest_time_left_minutes),
    ("GetQuestTimeLeftSeconds", task_quest_time_left_seconds),
];

const LIVE_QUEST_GLOBALS: &[(&str, SurfaceFn)] = &[
    // Original Retail/Forever QuestDataProvider reads supplied drop rows separately.
    (
        "GetNumQuestItemDrops",
        crate::c_api::quest_objectives::get_item_drop_count,
    ),
    (
        "GetQuestLogItemDrop",
        crate::c_api::quest_objectives::get_item_drop,
    ),
    ("GetQuestBackgroundMaterial", get_quest_background_material),
    ("GetTasksTable", build_tasks_table),
    ("GetTaskInfo", get_task_info),
    ("IsQuestCompletable", is_quest_completable),
    ("CompleteQuest", complete_quest),
    #[cfg(modern_retail_api)]
    (
        "ShowQuestComplete",
        crate::c_api::quest_readiness::show_remote_completion,
    ),
    #[cfg(modern_retail_api)]
    ("ShowQuestOffer", show_quest_offer),
];

/// The globals of `LIVE_QUEST_GLOBALS` that the Mists, Era and Anniversary quest window calls.
const CLASSIC_DIALOG_GLOBALS: &[(&str, SurfaceFn)] = &[
    ("GetQuestBackgroundMaterial", get_quest_background_material),
    ("IsQuestCompletable", is_quest_completable),
    ("CompleteQuest", complete_quest),
    // The Mists greeting panel calls it for each active quest.
    ("IsActiveQuestLegendary", is_active_quest_legendary),
];

const POPUP_GLOBALS: &[(&str, SurfaceFn)] = &[
    ("AddAutoQuestPopUp", add_auto_quest_popup),
    ("GetAutoQuestPopUp", get_auto_quest_popup),
    ("GetNumAutoQuestPopUps", get_num_auto_quest_popups),
    ("RemoveAutoQuestPopUp", remove_auto_quest_popup),
];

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
    ("GetQuestLogTimeLeft", get_quest_log_time_left),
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
    (
        "GetQuestLogRewardSkillPoints",
        get_reward_skill_points_nil_triplet,
    ),
    ("GetQuestLogRewardArtifactXP", return_zero),
    ("GetQuestLogRewardHonor", return_zero),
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
    ("GetQuestItemInfoLootType", get_quest_item_info_loot_type),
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
    ("GetRewardSkillPoints", get_reward_skill_points_nil_triplet),
    ("GetRewardArtifactXP", return_zero),
    ("GetRewardHonor", return_zero),
    ("GetSuggestedGroupSize", get_suggested_group_size),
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
    ("IsQuestSequenced", is_quest_sequenced),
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
    ("GetQuestLogCompletionText", get_quest_log_completion_text),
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

pub fn register_quest_info_handlers(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = super::ensure_global_table(state, "C_QuestLog");
    for (name, func) in QUEST_LOG_METHODS {
        if crate::c_api::c_quest_log_watches::ENABLED
            && matches!(
                *name,
                "GetNumQuestWatches"
                    | "GetQuestIDForQuestWatchIndex"
                    | "AddQuestWatch"
                    | "RemoveQuestWatch"
            )
        {
            continue;
        }
        table_set_rust_fn_static(state, table_ref, name, *func)?;
    }
    Ok(())
}

pub fn register_task_quest_handlers(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = super::ensure_global_table(state, "C_TaskQuest");
    for (name, func) in TASK_QUEST_METHODS {
        table_set_rust_fn_static(state, table_ref, name, *func)?;
    }
    Ok(())
}

pub fn register_quest_classification_handler(state: &mut LuaState) -> LuaResult<()> {
    fn get_quest_classification(state: &mut LuaState) -> LuaResult<u32> {
        use crate::lua_bridge::FromStack;
        let quest_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
        let classification = if super::is_world_quest(quest_id) {
            10.0
        } else {
            7.0
        };
        state.push(Val::Num(classification));
        Ok(1)
    }

    let table_ref = super::ensure_global_table(state, "C_QuestInfoSystem");
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetQuestClassification",
        get_quest_classification,
    )?;
    Ok(())
}

fn register_all_of(lua: &mut rilua::Lua, table: &[(&str, SurfaceFn)]) -> crate::Result<()> {
    for (name, func) in table {
        LuaApiMut::register_function(lua, name, *func)?;
    }
    Ok(())
}

fn register_classic_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-wrath")]
    super::wrath_gossip::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    crate::lua_api::globals::real::wrath_quest_dialog::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    register_all_of(lua, super::wrath_quest_log::LEGACY_READS)?;
    #[cfg(feature = "client-wrath")]
    register_all_of(lua, super::wrath_quest_watch::MANUAL_WATCH_FUNCTIONS)?;
    #[cfg(classic_client_api)]
    register_all_of(lua, super::classic_quest_watch::GLOBALS)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        LuaApiMut::register_function(
            lua,
            "GetQuestGreenRange",
            super::legacy_globals::get_quest_green_range,
        )?;
    }
    Ok(())
}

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
