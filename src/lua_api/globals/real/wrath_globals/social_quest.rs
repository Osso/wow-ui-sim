//! Quest log, unit menus, social, LFD, LFR and PvP.

use super::loot;
use super::quest_actions as actions;
use super::quest_log as log;
use super::quest_rewards as rewards;
use super::quest_timers as timers;
use super::social;
use super::social_guild as guild;
use super::unit_menu as menu;
use super::{Aliases, Functions};

pub(super) const FUNCTIONS: Functions = &[
    ("AddFriend", social::add_friend),
    ("AddIgnore", social::add_ignore),
    ("AddOrDelIgnore", social::add_or_del_ignore),
    ("AddOrRemoveFriend", social::add_or_remove_friend),
    ("CollapseQuestHeader", log::collapse_quest_header),
    ("ConvertToRaid", social::convert_to_raid),
    ("DeclineQuest", actions::decline_quest),
    ("DelIgnore", social::del_ignore),
    ("DemoteAssistant", menu::demote_assistant),
    ("ExpandQuestHeader", log::expand_quest_header),
    ("GetDungeonDifficulty", menu::get_dungeon_difficulty),
    ("GetNumQuestLogChoices", rewards::get_num_quest_log_choices),
    ("GetNumQuestLogEntries", log::get_num_quest_log_entries),
    ("GetPVPDesired", menu::get_pvp_desired),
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
    ("GetRaidDifficulty", menu::get_raid_difficulty),
    ("GetRewardMoney", rewards::get_reward_money),
    ("GetSelectedIgnore", social::get_selected_ignore),
    (
        "GetWhoInfo",
        crate::lua_api::globals::missing_surface::friend_list::get_who_info_tuple,
    ),
    ("GuildDemote", guild::guild_demote),
    ("GuildRosterSetOfficerNote", guild::set_officer_note),
    ("GuildRosterSetPublicNote", guild::set_public_note),
    (
        "HasFullControl",
        crate::c_api::c_loss_of_control::has_full_control,
    ),
    ("InviteUnit", menu::invite_unit),
    ("IsRaidOfficer", menu::is_raid_officer),
    ("IsUnitOnQuest", log::is_unit_on_quest),
    ("LootSlotIsItem", loot::loot_slot_is_item),
    ("PromoteToAssistant", menu::promote_to_assistant),
    ("QuestLogPushQuest", actions::quest_log_push_quest),
    ("RemoveFriend", social::remove_friend),
    ("ResetInstances", menu::reset_instances),
    ("SelectQuestLogEntry", log::select_quest_log_entry),
    ("SetDungeonDifficulty", menu::set_dungeon_difficulty),
    ("SetFriendNotes", social::set_friend_notes),
    (
        "SetGuildRosterShowOffline",
        guild::set_guild_roster_show_offline,
    ),
    ("SetLootMethod", menu::set_loot_method),
    ("SetPVP", menu::set_pvp),
    ("SetRaidDifficulty", menu::set_raid_difficulty),
    ("ShiftQuestWatches", actions::shift_quest_watches),
    ("SortGuildRoster", guild::sort_guild_roster),
    ("SortWho", crate::c_api::who_routing::sort_who),
    ("StartDuel", menu::start_duel),
];

pub(super) const ALIASES: Aliases = &[
    ("CanEditOfficerNote", "C_GuildInfo", "CanEditOfficerNote"),
    ("CanViewOfficerNote", "C_GuildInfo", "CanViewOfficerNote"),
    (
        "GetAutoCompletePresenceID",
        "C_AutoComplete",
        "GetAutoCompletePresenceID",
    ),
    ("GetIgnoreName", "C_FriendList", "GetIgnoreName"),
    ("GetNumIgnores", "C_FriendList", "GetNumIgnores"),
    ("GetNumWhoResults", "C_FriendList", "GetNumWhoResults"),
    ("GuildRoster", "C_GuildInfo", "GuildRoster"),
    ("PromoteToLeader", "C_PartyInfo", "PromoteToLeader"),
    ("SetGuildInfoText", "C_GuildInfo", "SetInfoText"),
    ("SetSelectedIgnore", "C_FriendList", "SetSelectedIgnore"),
];
