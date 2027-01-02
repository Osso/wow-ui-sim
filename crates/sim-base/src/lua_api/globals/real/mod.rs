pub mod admin_fields;
pub mod arena_season;
pub mod bank_reagents;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub mod battle_net_friends;
pub mod bnet_blocked_list;
pub mod character_list_flags;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub mod classic_crafting;
#[cfg(classic_client_api)]
pub mod classic_inspect_pvp;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_profession_values;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub mod classic_spellbook;
pub mod client_info;
pub mod companions;
#[cfg(not(feature = "client-wrath"))]
pub mod configuration_warnings;
pub mod console_presentation;
pub mod cursor_model;
pub mod cursor_presentation;
pub mod death_release;
pub mod display_channels;
#[cfg(modern_retail_api)]
pub mod essence;
#[cfg(not(feature = "client-wrath"))]
pub mod exception_report;
#[cfg(not(feature = "client-wrath"))]
pub mod expansion_display;
#[cfg(feature = "client-wowforever")]
pub mod forever_difficulty_info;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod game_message_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod glancing;
pub mod global_observations;
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
pub mod glue_feature_status;
pub mod glue_state;
pub mod guild_bank_logs;
pub mod guild_membership;
#[cfg(community_api)]
pub mod guild_rewards;
pub mod guild_tabard;
pub mod heal_prediction;
pub mod input_mode;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod inspect_honor;
#[cfg(unit_secrecy_api)]
pub mod instanced_identity;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
#[cfg(classic_client_api)]
pub mod known_spell_names;
#[cfg(not(modern_retail_api))]
pub mod legacy_skills;
pub mod lfd_deserter;
pub mod lfd_lock_requests;
#[cfg(group_finder_api)]
pub mod lfd_role_shortage;
#[cfg(group_finder_api)]
pub mod lfg_completion;
pub mod lfg_ready_check;
pub mod lfg_role_check;
pub mod macro_getters;
pub mod math_extensions;
pub mod merchant_buyback;
pub mod merchant_item_link;
pub mod merchant_purchases;
#[cfg(feature = "client-mists")]
pub mod mists_pvp_queues;
pub mod modifier_keys;
pub mod mouse_probes;
#[cfg(feature = "retail-12-0-5")]
pub mod nameplate_display;
pub mod pet_bar;
pub mod pet_spell_book;
pub mod pet_stats;
pub mod player_actions;
pub mod player_requests;
pub mod portraits;
pub mod protected_globals;
pub mod publication_12_0_0;
#[cfg(not(feature = "client-wrath"))]
pub mod pvp_requests;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod pvp_talent_info;
pub mod quest_spell_target;
#[cfg(not(feature = "client-wrath"))]
pub mod raid_profiles;
pub mod region;
pub mod release_timer;
#[cfg(not(feature = "client-wrath"))]
pub mod runes;
pub mod screenshot;
pub mod secure_references;
pub mod session_exit;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod session_logging;
pub mod shapeshift;
#[cfg(feature = "simulated-mouse-input")]
pub mod simulate_mouse;
pub mod soft_targets;
pub mod sound_drivers;
pub mod source_location;
pub mod spell_confirmation_prompts;
pub mod spell_flyout_legacy;
pub mod stdlib_arguments;
#[cfg(not(feature = "client-wrath"))]
pub mod survey_cases;
pub mod table_extensions;
pub mod table_freeze;
pub mod talent_wipe;
pub mod texture_result;
pub mod totems;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod unit_observations;
#[cfg(community_api)]
pub mod unit_power_bars;
pub mod unit_roles;
pub mod unit_roles_assignment;
pub mod unit_secret_predicates;
pub mod unit_server_values;
pub mod unit_threat;
pub mod usage_errors;
pub mod vehicle_seats;
#[cfg(not(feature = "client-wrath"))]
pub mod war_games;
pub mod web_ticket;
pub mod window_mode;
#[cfg(feature = "client-wrath")]
pub mod wrath_achievements;
#[cfg(feature = "client-wrath")]
pub mod wrath_arena_teams;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
#[cfg(not(modern_retail_api))]
pub mod wrath_legacy_state;
#[cfg(feature = "client-wrath")]
pub mod wrath_quest_dialog;
#[cfg(feature = "client-wrath")]
pub mod wrath_raid_browser;
pub mod wrath_relic_slot;
#[cfg(feature = "client-wrath")]
pub mod wrath_server_lists;
pub mod wrath_spell_slots;
#[cfg(feature = "client-wrath")]
pub mod wrath_spellbook;
#[cfg(feature = "client-wrath")]
pub mod wrath_voice;

pub mod wrath_currency;

pub mod classic_bank;

pub mod inventory_candidates;

pub mod tabard_vendor;
