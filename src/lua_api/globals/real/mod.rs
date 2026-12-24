//! Real modeled Lua global surfaces.
//!
//! Modules here expose non-`C_*` Lua globals or mixins backed by simulator
//! state/behavior. Unmodeled compatibility defaults belong under
//! `lua_api::workarounds::{temporary,permanent}` instead.

pub(crate) mod achievement_eligibility;
pub(crate) mod achievement_ui_access;
pub mod action_bar_state;
pub mod action_highlights;
pub(crate) mod admin_fields;
pub(crate) mod ambiguate;
#[cfg(collections_api)]
pub(crate) mod arena_season;
pub(crate) mod bank_reagents;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) mod battle_net_account;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) mod battle_net_friends;
pub(crate) mod bit_library;
pub(crate) mod bnet_blocked_list;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) mod bnet_friend_actions;
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
pub(crate) mod bnet_friend_index;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod break_up_large_numbers;
pub(crate) mod build_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod camera_fov_defaults;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod channel_invites;
pub(crate) mod chat_type_index;
pub(crate) mod classic_character_select;
pub(crate) mod classic_cinematic;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) mod classic_craft;
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod classic_difficulty;
#[cfg(classic_client_api)]
pub(crate) mod classic_merchant;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) mod classic_pet_stable;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod classic_profession_values;
pub(crate) mod classic_quest_rewards;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) mod classic_spellbook;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod classic_trade_skill;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod classic_trade_skill_filters;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod classic_trainer;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod client_info;
pub mod combat_probes;
pub mod combat_stats;
pub mod combo_points;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod configuration_warnings;
pub(crate) mod console_presentation;
pub mod container_legacy;
pub mod cursor_model;
pub(crate) mod cursor_presentation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod dangerous_scripts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod death_release;
pub(crate) mod debug_environment;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod difficulty_info;
#[cfg(local_channel_api)]
pub(crate) mod display_channels;
pub(crate) mod display_scale;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod essence;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "retail-12-0-0"
))]
pub mod event_callbacks;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod expansion_display;
pub(crate) mod fast_string_sub;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod file_ids;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_difficulty_info;
#[cfg(modern_retail_api)]
pub mod forever_stat_contributions;
pub mod frame_level_helpers;
pub(crate) mod game_clock;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) mod game_message_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod glancing;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod global_observations;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod global_text;
pub(crate) mod glue_background;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) mod glue_character_season;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) mod glue_connection;
pub(crate) mod glue_enter_world;
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
pub mod glue_feature_status;
pub(crate) mod glue_save_character_order;
pub(crate) mod glue_select_character;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod glue_selection;
pub mod glue_state;
pub mod glyph_state;
pub mod gossip_probes;
pub(crate) mod group_role_counts;
pub(crate) mod guild_bank_logs;
pub(crate) mod guild_bank_withdrawal;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod guild_invites;
pub mod guild_logo;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod guild_membership;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod guild_rewards;
pub(crate) mod heal_prediction;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub mod input_interface;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod inspect_honor;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) mod instance_legacy;
#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
pub mod instanced_identity;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod item_dialogs;
pub mod item_legacy;
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) mod known_spell_names;
pub(crate) mod legacy_auction;
#[cfg(feature = "client-wrath")]
pub(crate) mod legacy_gamma;
pub(crate) mod legacy_guild_selection;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod legacy_reputation;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod legacy_skills;
#[cfg(feature = "client-wrath")]
pub(crate) mod legacy_sound;
#[cfg(classic_client_api)]
mod legacy_spell_book_verbs;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod legacy_talent_actions;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod legacy_talents;
pub(crate) mod lfd_deserter;
#[cfg(feature = "retail-12-1-5")]
pub mod lfd_lock_requests;
pub(crate) mod lfd_role_restrictions;
pub(crate) mod lfd_role_shortage;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod lfg_completion;
pub mod lfg_ready_check;
pub mod lfg_role_check;
pub mod locale_info;
pub mod loot_method;
pub mod loot_specialization;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod lua_time;
pub(crate) mod macro_getters;
pub(crate) mod macro_mutations;
pub mod math_extensions;
pub(crate) mod merchant_affordability;
pub mod merchant_buyback;
pub(crate) mod merchant_filter;
pub mod merchant_item_link;
pub(crate) mod merchant_offer_cost;
pub(crate) mod merchant_pickup;
pub(crate) mod merchant_purchases;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod merchant_repair;
mod merchant_requirements;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_inspect_pvp;
pub(crate) mod mixins;
pub mod modifier_keys;
pub mod mouse_probes;
#[cfg(feature = "client-wowforever")]
pub mod name_reservation;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod nameplate_display;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod neighborhood_invites;
pub mod net_stats;
#[cfg(feature = "retail-12-0-0")]
pub(crate) mod party_ai;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub(crate) mod performance_inputs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod performance_metrics;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod performance_observations;
pub mod pet_bar;
pub(crate) mod pet_spell_book;
pub mod pet_stats;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
pub(crate) mod player_actions;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod player_facing;
pub mod player_identity;
pub(crate) mod player_languages;
pub mod player_probes;
#[cfg(feature = "player-requests")]
pub(crate) mod player_requests;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod portraits;
pub mod preferred_interact;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod profession_spell_selection;
pub(crate) mod protected_globals;
pub mod publication_12_0_0;
pub(crate) mod publication_unit_12_0_0;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod pvp_talent_info;
pub(crate) mod quest_dialog;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) mod quest_faction_group;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod quest_giver;
#[cfg(feature = "quest-giver-requests")]
pub(crate) mod quest_giver_requests;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod quest_objective_info;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) mod quest_reward_reads;
pub(crate) mod quest_reward_values;
pub(crate) mod quest_spell_target;
#[cfg(feature = "raid-target-removal")]
pub(crate) mod raid_targets;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod recent_allies_location;
#[cfg(feature = "client-wrath")]
pub mod recruit_a_friend;
pub(crate) mod region;
pub(crate) mod release_timer;
#[cfg(not(modern_retail_api))]
pub(crate) mod reputation_placeholder_rows;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod reward_packs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod run_binding;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod runes;
pub(crate) mod screenshot;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod script_bucket_limits;
pub(crate) mod secure_helpers;
pub mod session_exit;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod session_logging;
pub mod shapeshift;
#[cfg(feature = "simulated-mouse-input")]
pub mod simulate_mouse;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod sound_drivers;
pub(crate) mod source_location;
pub mod specialization_helpers;
pub mod specialization_legacy;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod specialization_system;
#[cfg(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-retail",
    feature = "client-wowforever"
))]
pub(crate) mod spell_confirmation_prompts;
pub mod spell_flyout_legacy;
#[cfg(not(feature = "retail-12-0-0"))]
pub mod spell_tabs;
pub(super) mod stdlib_arguments;
#[cfg(modern_retail_api)]
pub mod string_extensions;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod system_events;
pub mod table_extensions;
pub mod table_freeze;
#[cfg(feature = "client-wowforever")]
pub(crate) mod talent_wipe;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    feature = "client-wowforever"
))]
pub(crate) mod taxi_map;
pub mod template_queries;
pub mod timerunning;
pub mod totems;
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
pub(crate) mod tracked_achievements;
pub(crate) mod trainer_services;
pub(crate) mod tutorial_requests;
pub mod ui_widget_container;
#[cfg(feature = "charged-power-points")]
pub(crate) mod unit_charged_power_points;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) mod unit_health_knowledge;
pub mod unit_interaction;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod unit_observations;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod unit_power_bars;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod unit_power_display_mod;
#[cfg(feature = "aura-containers")]
pub mod unit_relationships;
pub(crate) mod unit_roles;
#[cfg(feature = "unit-role-assignment")]
pub(crate) mod unit_roles_assignment;
pub(crate) mod unit_secret_predicates;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod unit_speed;
#[cfg(any(
    feature = "client-wowforever",
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )
))]
pub mod unit_spell_target_name;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod unit_stagger;
pub(crate) mod unit_threat;
pub(crate) mod utf8_case;
pub mod vehicle_possession;
#[cfg(feature = "vehicle-seats")]
pub mod vehicle_seats;
pub mod voice_chat_probes;
pub(crate) mod web_ticket;
pub(crate) mod window_mode;
pub use window_mode::WindowMode;
pub(crate) mod spell_autocast;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod spell_base_cooldown;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_achievements;
#[cfg(feature = "client-wrath")]
pub mod wrath_auction_catalog;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_autocomplete;
#[cfg(feature = "client-wrath")]
pub mod wrath_barber_shop;
#[cfg(feature = "client-wrath")]
pub mod wrath_calendar;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_containers;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_friends;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_globals;
pub(crate) mod wrath_guild_bank;
pub(crate) mod wrath_guild_info;
pub mod wrath_inventory_candidates;
#[cfg(feature = "client-wrath")]
pub mod wrath_item_socketing;
#[cfg(feature = "client-wrath")]
pub mod wrath_legacy;
#[cfg(feature = "client-wrath")]
pub mod wrath_legacy_lfg;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod wrath_legacy_state;
#[cfg(feature = "client-wrath")]
pub mod wrath_minimap_arrows;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_quest_dialog;
pub mod wrath_relic_slot;
pub mod wrath_spell_slots;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_spellbook;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_startup_queries;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_trade;
#[cfg(feature = "client-wrath")]
pub mod wrath_voice;
pub mod xp_honor_rest;

pub mod wrath_currency;

pub(crate) mod classic_bank;
pub(crate) mod classic_keyring;

pub mod inventory_candidates;

#[cfg(feature = "cinematic-summary")]
pub(crate) mod cinematic_summary;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod set_role_button;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod tabard_vendor;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod world_presence;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod closest_unit_position;

pub(crate) mod widget_metatables;
