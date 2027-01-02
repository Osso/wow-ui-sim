//! C_* namespace implementations.
//!
//! Real/state-backed surfaces live at the root of this module. Intentionally
//! unsupported compatibility gaps stay isolated under `permanent_shims`.

pub mod auction_commodity;
#[cfg(not(feature = "client-wrath"))]
pub mod c_behavioral_messaging;
#[cfg(black_market_api)]
pub mod c_black_market;
#[cfg(feature = "retail-12-1-5")]
pub mod c_cinematic_list;
pub mod c_encounter_journal_loot;
pub mod c_function_containers;
pub mod c_gossip_dialog;
pub mod c_guild_info;
pub mod c_heirloom;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_lore_text;
pub mod c_raid_locks;
pub mod c_recruit_a_friend;
pub mod c_reforge;
#[cfg(ptr_forever_api)]
pub mod c_skill_info;
pub mod c_tooltip_comparison;
#[cfg(feature = "retail-12-1-5")]
pub mod c_tooltip_info_battle_pet;
pub mod c_tooltip_info_currency;
pub mod c_tooltip_info_hyperlink;
#[cfg(collections_api)]
pub mod collection_observation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod event_toasts;
pub mod experience_preset;
#[cfg(feature = "garrison-host-inputs")]
pub mod garrison_catalogue;
#[cfg(feature = "garrison-host-inputs")]
pub mod garrison_values;
pub mod guild_charter;
#[cfg(not(feature = "client-wrath"))]
pub mod kiosk;
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub mod map_difficulty;
#[cfg(not(feature = "client-wrath"))]
pub mod performance_bar;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
pub mod wardrobe_items;
// The pinned TooltipInfoDocumentation.lua:710 declares GetPvpBrawl on Retail,
// PTR and Forever; the supplied-brawl model is compiled for the same profiles.
pub mod c_tooltip_info_possession;
pub mod c_tooltip_info_round7;
#[cfg(feature = "retail-12-1-5")]
pub use c_tooltip_info_battle_pet::BattlePetTooltipSnapshot;
pub use c_tooltip_info_round7::ItemInteractionTooltipInput;
pub use c_tooltip_info_round7::SlottedKeystoneTooltipInput;
pub mod c_tooltip_info_totem;
pub mod c_tooltip_info_weekly;
pub mod class_catalog;
pub mod classic_bag_slots;
#[cfg(classic_client_api)]
pub mod classic_loot_history;
pub mod collections_availability;
pub mod credits;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub mod currency_list;
pub mod forever_talents;
pub mod game_mode_display;
pub mod inspect_talents;
pub mod item_descriptor;
pub mod item_overlay;
pub mod item_quality_color;
pub mod item_tooltip;
pub mod journal_collected;
pub mod mount_filters;
pub mod mount_summon;
pub mod ptr_i4_game_rules;
#[cfg(feature = "client-ptr")]
pub mod ptr_store_override;
pub mod quest_objectives;
pub mod quest_party_progress;
pub mod quest_readiness;
pub mod quest_reward_spells;
pub mod quest_special_item;
pub mod recipe_rank_tooltip;
pub mod reincarnation;
#[cfg(not(feature = "client-wrath"))]
pub mod scripted_animations;
#[cfg(feature = "client-ptr")]
pub mod talebound;
pub mod tooltip_data;
pub mod tooltip_power_catalog_data;
pub mod trainer_service;
pub mod trait_group_currency;
pub mod trait_group_display;
pub mod ui_widget_manager;
pub mod video_capabilities;
pub mod video_window;
pub mod vignette_info;
pub mod who_routing;

pub mod abbreviated_number_formatter;
pub mod account_preferred_play;
pub mod action_count_info;
pub use action_count_info::ActionUseCountInfo;
pub mod action_button_hover;
pub mod action_combat_range_check;
pub mod action_macros;
#[cfg(not(feature = "client-wrath"))]
pub mod action_range_check;
#[cfg(feature = "action-spell-range")]
pub mod action_spell_range;
pub mod action_usability;
#[cfg(community_api)]
pub mod addon_messages;
pub mod ammo_slot;
#[cfg(not(feature = "client-wrath"))]
pub mod aura_duration;
#[cfg(feature = "retail-12-0-5")]
pub mod aura_entry;
#[cfg(feature = "retail-12-0-5")]
pub mod aura_entry_ids;
pub mod bag_placement;
pub mod c_action_bar_counts;
pub mod c_addon_profiler;
pub mod c_addons;
pub mod c_adventure_journal;
pub mod c_allied_races;
pub mod c_area_poi_info;
pub mod c_artifact_ui;
pub mod c_auth_challenge;
pub mod c_azerite_empowered_item;
pub mod c_barber_shop;
pub mod c_battle_net;
pub mod c_calendar;
pub mod c_campaign_info;
pub mod c_catalog_shop_products;
pub mod c_challenge_mode;
pub mod c_character_creation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_character_creation_customizations;
pub mod c_character_creation_naming;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_character_creation_submit;
#[cfg(feature = "client-ptr")]
pub mod c_character_creation_submit_ptr;
pub mod c_character_creation_trial_boost;
mod c_character_creation_trial_boost_data;
pub mod c_character_services;
pub mod c_chromie_time;
#[cfg(not(feature = "client-wrath"))]
pub mod c_class_trial;
pub mod c_click_bindings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_client_scene;
pub mod c_club_finder;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_combat_audio_alert;
pub mod c_combat_log;
pub mod c_combat_text;
pub mod c_commentator;
pub mod c_content_tracking;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_contribution_collector;
pub mod c_cooldown_viewer;
pub mod c_creature_info;
pub mod c_cursor;
pub mod c_curve_util;
pub mod c_customer_order_favorites;
pub mod c_damage_meter;
pub mod c_date_and_time;
pub mod c_death_info;
pub mod c_delves_entrance;
pub mod c_district_utils;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_dye_color;
pub mod c_edit_mode_cache;
pub mod c_encounter_events;
pub mod c_encounter_journal_map;
pub mod c_encounter_timeline;
#[cfg(feature = "encounter-warning-settings")]
pub mod c_encounter_warnings;
pub mod c_friend_list;
pub mod c_game_rules;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_followers;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_landing_page;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_garrison_mission_lists;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_shipments;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_garrison_talents;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_trees;
pub mod c_housing;
pub mod c_housing_bundles;
pub mod c_input_interface_style;
pub mod c_instance_encounter;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_islands_queue;
pub mod c_item_interaction;
pub mod c_legendary_crafting;
pub mod c_lfg_info;
pub mod c_lfg_list_applicants;
pub mod c_lfg_list_creation;
pub mod c_lfg_list_members;
#[cfg(feature = "lfg-endgame-edit-policy")]
pub mod c_lfg_list_policy;
pub mod c_lfg_list_roles;
pub mod c_lfg_list_search;
pub mod c_login;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_loot_journal;
pub mod c_major_factions;
pub mod c_map;
pub mod c_mythic_plus;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub mod c_mythic_plus_calendar;
#[cfg(any(
    feature = "nameplate-configuration",
    feature = "nameplate-hit-test-insets"
))]
pub mod c_nameplate_manager;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod c_navigation;
pub mod c_neighborhood_initiative;
#[cfg(modern_retail_api)]
pub mod c_obliterum;
pub mod c_paper_doll_info;
pub mod c_party_info;
pub mod c_perks_categories;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_perks_program;
#[cfg(modern_retail_api)]
pub mod c_pet_forever;
pub mod c_pet_journal;
pub mod c_pet_journal_hover;
pub mod c_pet_talent_tree;
pub mod c_ping_secure;
pub mod c_player_info_guid;
pub mod c_player_interaction_manager;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_player_mentorship;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_prey;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_prof_specs_presentation;
pub mod c_pvp;
#[cfg(not(feature = "client-wrath"))]
pub mod c_pvp_crowd_control;
pub mod c_quest_info_system;
pub mod c_quest_log;
pub mod c_quest_log_watches;
pub mod c_quest_offer;
#[cfg(not(feature = "client-wrath"))]
pub mod c_quest_session;
pub mod c_scrapping_machine;
pub mod c_shared_character_services;
pub mod c_soulbind_tree;
pub mod c_super_track;
#[cfg(feature = "client-wowforever")]
pub mod c_swing_timer;
#[cfg(modern_retail_api)]
pub mod c_talking_head;
pub mod c_taxi_map;
pub mod challenge_run;
pub mod chat_channel_observations;
#[cfg(not(modern_retail_api))]
pub mod classic_tracking;
pub(crate) mod collection_name_search;
pub mod combat_log_history;
pub mod container_preferences;
pub mod container_purchase;
pub mod container_quest;
pub mod creature_family;
pub mod creature_type;
pub mod engraving_inputs;
pub mod external_event_url;
pub mod forever_startup;
pub mod generic_widget_display;
pub mod lfg_dungeon_catalog;
pub mod lfr_availability;
pub mod modified_instance;
pub mod perks_activities;
pub mod pet_orders;
pub mod profession_spec_inputs;
pub mod pvp_match_type;
pub mod quest_map_observations;
pub mod ranged_slot;
pub mod retained_chat_lines;
pub(crate) use lfr_availability::stock_lfr_availability;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod outfit_entry;
pub mod store_public_eligibility;
pub mod transmog_availability;
pub use c_quest_log_watches::QuestWatchType;
pub(crate) use c_quest_log_watches::seed_quest_watch_types;
pub mod addon_message_prefixes;
pub mod c_recent_allies;
pub mod c_report_system;
pub mod c_reputation;
pub mod c_roleset;
pub mod c_scenario_info;
pub mod c_secrets;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_social_queue;
pub mod c_social_ui;
pub mod c_sound;
pub mod c_spec;
pub mod c_spectating_ui;
pub mod c_spell;
pub mod c_spell_book;
#[cfg(feature = "spell-classification-queries")]
pub mod c_spell_classification;
#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
pub mod c_spell_counts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_spell_deadly_debuff;
pub mod c_stable_info;
pub mod c_store_secure_vas;
pub mod c_texture;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pvp_talent;
pub mod c_trade_skill_crafting_ui;
pub mod c_trade_skill_favorites;
pub mod c_trade_skill_filter;
pub mod c_trade_skill_quality;
#[cfg(feature = "client-mists")]
pub mod mists_faction_catalog;
#[cfg(classic_client_api)]
pub mod mists_r88ai;
pub mod reputation_model;
#[cfg(not(feature = "client-wrath"))]
pub mod secure_transfer;
#[cfg(modern_retail_api)]
pub mod specialization_overrides;
pub mod spell_overrides;
#[cfg(modern_retail_api)]
pub mod spell_reagent_inventory;
pub mod store_catalog_model;
pub mod store_glue_model;
pub mod store_guid;
pub mod store_vas_model;
pub mod target_spell;
#[cfg(modern_retail_api)]
pub mod trait_currency_reset;
// The pinned TransmogItemsDocumentation.lua declares this model on Mists, Era,
// Anniversary and Forever, in addition to the Retail API epochs.
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod c_transmog_collection;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_channels;
pub mod c_voice_chat_devices;
pub mod c_voice_chat_settings;
pub use c_voice_chat_settings::forever::VoiceSession;
pub mod aura_cancellation;
pub mod c_achievement_telemetry;
pub mod c_color_overrides;
#[cfg(modern_retail_api)]
pub mod c_live_event;
#[cfg(feature = "maw-power-model")]
pub mod c_spell_maw_powers;
#[cfg(collections_api)]
pub mod c_toy_box_filters;
pub mod c_toy_box_info;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod c_transmog_outfit_info;
pub mod c_transmog_sets;
pub mod c_trophy;
pub mod c_ui;
pub mod c_ui_color;
pub mod c_unit_aura_classification;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_cooldown_spells;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_speak;
pub mod c_weather;
pub mod c_weekly_rewards;
pub mod charge_state;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_expressions;
#[cfg(modern_retail_api)]
pub mod class_talent_configs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod class_talent_save;
mod club_changes;
pub mod club_model;
pub mod club_self_invitations;
pub mod club_tickets;
pub mod container_inventory;
pub mod cooldown_duration;
pub mod crafting_execution;
pub mod crafting_input;
pub mod crafting_reagents;
pub mod crafting_tables;
pub mod cursor_hold;
pub mod cursor_return;
pub mod duration_clock;
pub mod encoding_util;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod intl_native;
pub mod item_count;
pub mod item_location;
pub mod item_spell;
pub mod item_stats;
pub mod item_upgrade_eligibility;
pub mod item_upgrade_preview;
pub mod luaobject;
pub mod merchant_repair;
pub mod new_items;
pub mod owned_stock;
#[cfg(any(feature = "retail-12-0-7", feature = "housing-room-queries"))]
pub mod patch_12_0_7_inputs;
pub mod spell_tooltip;
pub mod spell_tooltip_cooldown;
pub mod spell_tooltip_cost;
#[cfg(feature = "client-mists")]
pub mod talent_clear;
pub mod talent_spell;
pub mod unit_aura_access;
pub mod url_texture_inputs;
pub use item_stats::ItemStatsState;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod item_set_bonuses;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use item_set_bonuses::ItemSetBonuses;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_ping_texture_kits;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use c_ping_texture_kits::PingDefaultOptions;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use c_ping_texture_kits::PingTextureKits;
pub mod c_loss_of_control;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_professions;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_talents;
#[cfg(feature = "client-mists")]
pub mod mists_glyphs;
#[cfg(feature = "client-mists")]
pub mod mists_talents;
#[cfg(feature = "native-duration-formatting")]
pub mod native_icu;
pub mod numeric_formatter;
#[cfg(any(
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod numeric_rule_formatter;
pub mod on_update_modes;
pub mod permanent_shims;
pub mod player_conditions;
pub mod private_aura_anchors;
pub mod private_aura_data;
#[cfg(not(feature = "client-wrath"))]
pub mod private_aura_sounds;
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub mod profession_catalog;
pub mod seconds_formatter;
#[cfg(feature = "base-spell-relationships")]
pub mod spell_base;
#[cfg(feature = "timed-signal-maps")]
pub mod timed_signal_map;
pub mod tooltip_getter_args;
#[cfg(feature = "retail-12-0-5")]
pub mod tooltip_item_context;
#[cfg(feature = "retail-12-0-5")]
pub use tooltip_item_context::ItemTooltipContext;
pub mod weapon_enchants;
pub mod world_loot_object;

#[cfg(modern_retail_api)]
pub mod c_game_pad;
#[cfg(ptr_forever_api)]
pub mod c_gamepad_ui;
#[cfg(modern_retail_api)]
pub mod gamepad_configuration;
#[cfg(modern_retail_api)]
pub mod gamepad_runtime;
pub mod voice_provider_enum;

pub mod c_tts_settings;
pub mod helpers;
pub mod number_argument;
pub(crate) use helpers::parse_numeric_string;
#[cfg(feature = "retail-12-0-0")]
pub mod patch_retired_members;
pub mod restricted_actions;
#[cfg(feature = "retail-12-0-0")]
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::global_val;
#[cfg(feature = "retail-12-0-0")]
pub(crate) use helpers::mark_namespace_keys_removed;

pub fn supports_super_tracking() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

#[cfg(not(feature = "client-wrath"))]
pub mod pet_battle_runtime_model;

pub mod lfg_proposal_catalog;
