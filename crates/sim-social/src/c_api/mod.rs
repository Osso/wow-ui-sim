pub mod account_preferred_play;
#[cfg(community_api)]
pub mod addon_messages;
pub mod c_account_info;
pub mod c_account_services;
pub mod c_auth_challenge;
pub mod c_auto_complete;
pub mod c_battle_net;
#[cfg(feature = "bnet-friend-social")]
pub(crate) mod c_battle_net_friend_search;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub(crate) mod c_battle_net_invite;
pub mod c_calendar;
pub mod c_challenge_mode;
pub mod c_character_creation;
pub mod c_character_services;
pub mod c_chat_bubbles;
#[cfg(not(feature = "client-wrath"))]
pub mod c_chat_info;
pub mod c_club;
pub mod c_club_finder;
pub mod c_combat_log;
pub mod c_commentator;
pub mod c_damage_meter;
pub mod c_discord;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod c_discord_admin;
pub mod c_district_utils;
pub mod c_encounter_events;
pub mod c_encounter_timeline;
#[cfg(feature = "encounter-warning-settings")]
pub mod c_encounter_warnings;
pub mod c_friend_list;
pub mod c_friend_list_edit;
pub mod c_glue;
pub mod c_guild_info;
pub mod c_instance_encounter;
pub mod c_instance_leaver;
pub mod c_lfg_info;
pub mod c_lfg_list_active_entry;
pub mod c_lfg_list_applicants;
pub mod c_lfg_list_creation;
pub mod c_lfg_list_filter;
pub mod c_lfg_list_members;
#[cfg(feature = "lfg-endgame-edit-policy")]
pub mod c_lfg_list_policy;
pub mod c_lfg_list_roles;
pub mod c_lfg_list_search;
pub mod c_login;
pub mod c_map;
pub mod c_mythic_plus;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub mod c_mythic_plus_calendar;
pub mod c_party_info;
pub mod c_ping_secure;
pub mod c_player_info_guid;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_player_mentorship;
pub mod c_pvp;
#[cfg(not(feature = "client-wrath"))]
pub mod c_pvp_crowd_control;
pub mod c_raid_locks;
pub mod c_recent_allies;
pub mod c_recruit_a_friend;
pub mod c_report_system;
pub mod c_shared_character_services;
pub mod c_social;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_social_queue;
pub mod c_social_restrictions;
pub mod c_social_ui;
pub mod c_spec;
pub mod c_store_glue;
pub mod c_store_secure_catalog;
pub mod c_store_secure_vas;
pub mod c_summon_info;
pub mod c_voice_chat_activity;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_channels;
pub mod c_voice_chat_devices;
pub mod c_voice_chat_login;
pub(crate) mod c_voice_chat_remote_voices;
pub mod c_voice_chat_settings;
pub mod challenge_run;
pub mod chat_channel_observations;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_channel_settings;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_lines;
#[cfg(chat_lockdown_api)]
pub mod chat_messaging_lockdown;
pub mod class_catalog;
pub mod combat_log_history;
pub mod experience_preset;
pub mod forever_startup;
pub mod forever_talents;
pub mod guild_charter;
pub(crate) mod guild_rank_order;
pub mod item_descriptor;
#[cfg(not(feature = "client-wrath"))]
pub mod kiosk;
pub mod lfg_dungeon_catalog;
pub mod lfg_languages;
pub(crate) mod lfg_role_check;
pub mod lfr_availability;
#[cfg(feature = "client-ptr")]
pub mod ptr_store_override;
pub mod pvp_match_type;
pub mod raid_subgroups;
pub mod retained_chat_lines;
pub mod scenario_finder_availability;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
pub mod store_catalog_model;
pub mod store_glue_model;
pub mod store_guid;
pub mod store_public_eligibility;
pub mod store_vas_model;
pub mod trait_group_display;
pub mod who_routing;
pub(crate) use c_voice_chat_settings::forever::project_forever_voice_channel;
pub mod c_social_contract_glue;
pub mod c_ui_color;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_speak;
#[cfg(not(feature = "client-wrath"))]
pub mod c_voice_chat_volume;
pub mod c_wow_token_glue;
pub mod c_wow_token_public;
pub mod c_wow_token_ui;
pub mod c_wowtoken_secure;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_decoration;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_expressions;
mod club_changes;
mod club_chat_channels;
pub mod club_inputs;
pub mod club_members;
pub mod club_model;
pub mod club_self_invitations;
mod club_settings;
pub mod club_tickets;
pub mod club_unread;
pub mod crafting_input;
pub mod cursor_hold;
pub mod cursor_return;
pub mod helpers;
pub mod item_location;
pub mod item_spell;
pub mod new_items;
pub mod number_argument;
#[cfg(any(feature = "retail-12-0-7", feature = "housing-room-queries"))]
pub mod patch_12_0_7_inputs;
pub mod permanent_shims;
pub mod unit_aura_access;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use helpers::bad_argument;
pub(crate) use helpers::parse_numeric_string;
pub mod reserved_chat_windows;
pub mod restricted_actions;

#[cfg(modern_retail_api)]
pub(crate) use helpers::ensure_enum_table;
pub(crate) use helpers::ensure_namespace;
#[cfg(feature = "aura-instance-enumeration")]
#[cfg(modern_retail_api)]
pub(crate) use helpers::ensure_paired_table_field;
pub(crate) use helpers::ensure_secure_namespace;
pub(crate) use helpers::global_val;
pub(crate) use helpers::mark_namespace_keys_removed;
pub(crate) use helpers::set_global_val;
#[cfg(modern_retail_api)]
pub(crate) use helpers::set_namespace_member;

pub mod lfg_reward_writer;
