//! C_* namespace implementations.
//!
//! Real/state-backed surfaces live at the root of this module. Intentionally
//! unsupported compatibility gaps stay isolated under `permanent_shims`.

pub(crate) mod auction_commodity;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod auction_result_reads;
pub(crate) mod azerite_essence_spell_selector;
mod c_account_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_behavioral_messaging;
#[cfg(black_market_api)]
pub(crate) mod c_black_market;
#[cfg(feature = "retail-12-1-5")]
pub mod c_cinematic_list;
pub(crate) mod c_class_color;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) mod c_encounter_journal_difficulty;
pub(crate) mod c_encounter_journal_loot;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod c_flyout;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod c_function_containers;
pub mod c_gossip_dialog;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod c_gossip_info_poi;
pub mod c_guild_info;
pub mod c_heirloom;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_lore_text;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_raid_locks;
pub mod c_recruit_a_friend;
pub(crate) mod c_reforge;
#[cfg(ptr_forever_api)]
pub mod c_skill_info;
pub(crate) mod c_tooltip_comparison;
pub(crate) mod c_tooltip_info_artifact_item;
pub(crate) mod c_tooltip_info_artifact_power;
pub(crate) mod c_tooltip_info_azerite_essence;
pub(crate) mod c_tooltip_info_azerite_power;
pub(crate) mod c_tooltip_info_bag_child;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod c_tooltip_info_battle_pet;
pub(crate) mod c_tooltip_info_conduit;
pub mod c_tooltip_info_currency;
pub(crate) mod c_tooltip_info_enhanced_conduit;
pub(crate) mod c_tooltip_info_equipment_set;
pub mod c_tooltip_info_hyperlink;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_tooltip_info_instance_lock;
pub(crate) mod c_tooltip_info_inventory_by_id;
pub(crate) mod c_tooltip_info_item_key;
#[cfg(modern_retail_api)]
pub(crate) mod c_tooltip_info_item_sources;
pub(crate) mod c_tooltip_info_loot;
#[cfg(modern_retail_api)]
pub(crate) mod c_tooltip_info_merchant_cost;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_tooltip_info_pet_action;
#[cfg(collections_api)]
pub(crate) mod collection_observation;
pub(crate) mod color_conversions;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod event_toasts;
pub(crate) mod experience_preset;
#[cfg(feature = "garrison-host-inputs")]
mod garrison_catalogue;
#[cfg(feature = "garrison-host-inputs")]
mod garrison_values;
pub(crate) mod guild_charter;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod kiosk;
#[cfg(not(feature = "client-wrath"))]
pub mod performance_bar;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod scenario_observations;
pub(crate) mod tooltip_azerite_catalog_data;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod tooltip_info_retail_epoch_and_forever;
pub(crate) mod turn_strafe;
pub(crate) mod wardrobe_items;
// The pinned TooltipInfoDocumentation.lua:710 declares GetPvpBrawl on Retail,
// PTR and Forever; the supplied-brawl model is compiled for the same profiles.
pub(crate) mod c_tooltip_info_possession;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod c_tooltip_info_pvp_brawl;
pub(crate) mod c_tooltip_info_round7;
#[cfg(feature = "retail-12-1-5")]
pub use c_tooltip_info_battle_pet::BattlePetTooltipSnapshot;
pub use c_tooltip_info_round7::{
    ItemInteractionTooltipInput, ItemInteractionTooltipLine, SlottedKeystoneKeyFloor,
    SlottedKeystoneTooltipInput,
};
#[cfg(modern_retail_api)]
mod aura_stat_changes;
pub(crate) mod c_tooltip_info_totem;
pub(crate) mod c_tooltip_info_weekly;
pub mod chr_select_screen_data;
pub(crate) mod class_catalog;
pub(crate) mod classic_bag_slots;
#[cfg(classic_client_api)]
pub(crate) mod classic_loot_history;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) mod classic_startup_data;
pub(crate) mod collections_availability;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod covenant_display;
pub mod credits;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub mod currency_list;
pub mod forever_talents;
pub(crate) mod game_mode;
pub mod game_mode_display;
pub(crate) mod game_rules_personal_resource;
pub(crate) mod game_rules_strata;
pub(crate) mod game_rules_visibility;
pub(crate) mod inspect_talents;
pub mod item_descriptor;
pub mod item_overlay;
pub(crate) mod item_quality_color;
pub mod item_tooltip;
pub(crate) mod journal_collected;
#[cfg(modern_retail_api)]
mod legacy_talent_globals;
#[cfg(modern_retail_api)]
mod modern_retail_functions;
pub mod mount_filters;
#[cfg(collections_api)]
pub(crate) mod mount_pickup;
pub(crate) mod mount_summon;
pub(crate) mod mount_usability;
#[cfg(feature = "client-ptr")]
mod ptr_functions;
pub(crate) mod ptr_i4_game_rules;
#[cfg(feature = "client-ptr")]
pub mod ptr_store_override;
pub(crate) mod quest_difficulty;
pub mod quest_objectives;
pub mod quest_party_progress;
pub mod quest_readiness;
pub(crate) mod quest_reward_currencies;
pub mod quest_reward_spells;
pub mod quest_special_item;
pub mod recipe_rank_tooltip;
pub(crate) mod reincarnation;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod scripted_animations;
#[cfg(any(feature = "client-wowforever", vanilla_client_api))]
pub(crate) mod specialization_system;
#[cfg(feature = "client-ptr")]
pub(crate) mod talebound;
pub(crate) mod task_quest;
pub(crate) mod tooltip_data;
pub(crate) mod tooltip_power_catalog_data;
pub mod trainer_service;
pub mod trait_group_currency;
pub mod trait_group_display;
pub mod ui_widget_manager;
pub mod video_capabilities;
pub(crate) mod video_texture_capability;
pub(crate) mod video_window;
pub(crate) mod vignette_info;
pub mod who_routing;

pub(crate) mod abbreviated_number_formatter;
pub(crate) mod absent_namespaces;
pub(crate) mod account_preferred_play;
pub mod action_count_info;
pub use action_count_info::ActionUseCountInfo;
pub mod action_button_hover;
pub mod action_combat_range_check;
pub mod action_macros;
#[cfg(not(feature = "client-wrath"))]
pub mod action_range_check;
pub mod action_repeat;
pub(crate) mod action_slot;
#[cfg(feature = "action-spell-range")]
pub mod action_spell_range;
pub mod action_usability;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
mod addon_messages;
pub(crate) mod ammo_slot;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
mod api_gaps_44_tests;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub(crate) mod applied_item_transmog;
#[cfg(not(feature = "client-wrath"))]
pub mod aura_duration;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod aura_entry;
#[cfg(feature = "retail-12-0-5")]
pub mod aura_entry_ids;
pub(crate) mod aura_filter;
pub mod bag_info;
pub(crate) mod bag_placement;
pub mod c_account_services;
pub(crate) mod c_achievement_info_relations;
pub(crate) mod c_action_bar;
pub(crate) mod c_action_bar_counts;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_action_bar_loss_of_control;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_action_bar_queries;
pub(crate) mod c_action_bar_spell_slots;
pub mod c_addon_profiler;
pub mod c_addons;
pub(crate) mod c_addons_local_table;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_adventure_journal;
pub mod c_allied_races;
pub mod c_ardenweald_gardening;
pub mod c_area_poi_info;
pub mod c_arrow_callout_manager;
pub mod c_artifact_ui;
pub(crate) mod c_assisted_combat_action;
#[cfg(feature = "aura-containers")]
pub mod c_aura_container_util;
pub mod c_auth_challenge;
pub mod c_auto_complete;
pub mod c_azerite_empowered_item;
pub mod c_azerite_essence;
pub mod c_azerite_item;
pub mod c_barber_shop;
pub mod c_battle_net;
#[cfg(feature = "bnet-friend-social")]
pub(crate) mod c_battle_net_friend_search;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub(crate) mod c_battle_net_invite;
pub mod c_calendar;
pub mod c_campaign_info;
pub mod c_catalog_shop;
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
#[cfg(test)]
mod c_character_creation_trial_boost_tests;
pub mod c_character_services;
pub mod c_chat_bubbles;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod c_chat_info;
pub mod c_chromie_time;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_class_trial;
pub(crate) mod c_click_bindings;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_click_bindings_spell;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_client_scene;
pub mod c_club;
pub(crate) mod c_club_finder;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) mod c_combat_audio_alert;
pub(crate) mod c_combat_log;
pub mod c_combat_text;
pub(crate) mod c_commentator;
pub(crate) mod c_console;
pub mod c_content_tracking;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_contribution_collector;
pub mod c_cooldown_viewer;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) mod c_crafting_orders;
pub(crate) mod c_creature_info;
pub mod c_cursor;
pub mod c_curve_util;
mod c_customer_order_favorites;
pub mod c_damage_meter;
pub(crate) mod c_date_and_time;
pub(crate) mod c_death_info;
pub mod c_death_recap;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod c_debug;
pub(crate) mod c_delves_entrance;
pub mod c_discord;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) mod c_discord_admin;
pub mod c_district_utils;
mod c_dungeon_score_rarity;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_dye_color;
#[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
mod c_edit_mode;
pub mod c_edit_mode_cache;
pub mod c_encounter_events;
pub(crate) mod c_encounter_journal_map;
pub(crate) mod c_encounter_timeline;
#[cfg(feature = "encounter-warning-settings")]
pub(crate) mod c_encounter_warnings;
pub(crate) mod c_engraving;
pub(crate) mod c_event_scheduler;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_expansion_trial;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod c_frame_manager;
pub(crate) mod c_friend_list;
pub(crate) mod c_friend_list_edit;
pub(crate) mod c_game_rules;
#[cfg(modern_retail_api)]
mod c_garrison_adventures;
mod c_garrison_currency;
#[cfg(modern_retail_api)]
pub(crate) mod c_garrison_damage_classes;
#[cfg(feature = "garrison-host-inputs")]
mod c_garrison_follower_xp;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) mod c_garrison_followers;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) mod c_garrison_landing_page;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_garrison_mission_lists;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) mod c_garrison_missions;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) mod c_garrison_shipments;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_garrison_talents;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod c_garrison_trade_skill;
#[cfg(feature = "garrison-host-inputs")]
pub mod c_garrison_trees;
pub mod c_glue;
pub mod c_housing;
pub mod c_housing_bundles;
pub mod c_input_interface_style;
pub mod c_instance_encounter;
pub(crate) mod c_instance_leaver;
pub mod c_intl;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_islands_queue;
pub mod c_item_interaction;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) mod c_key_bindings;
pub mod c_legendary_crafting;
#[cfg(modern_retail_api)]
mod c_level_squish;
pub mod c_lfg_info;
pub(crate) mod c_lfg_list_active_entry;
pub mod c_lfg_list_applicants;
pub mod c_lfg_list_creation;
pub(crate) mod c_lfg_list_filter;
pub mod c_lfg_list_members;
#[cfg(feature = "lfg-endgame-edit-policy")]
pub mod c_lfg_list_policy;
pub mod c_lfg_list_roles;
pub mod c_lfg_list_search;
#[cfg(feature = "rest-policy-flags")]
mod c_limited_input;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_lobby_matchmaker_info;
pub(crate) mod c_log;
pub mod c_login;
pub(crate) mod c_loot;
pub mod c_loot_history;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_loot_journal;
pub(crate) mod c_mac_options;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) mod c_macro;
pub(crate) mod c_mail;
pub mod c_major_factions;
pub mod c_map;
pub(crate) mod c_map_bounties;
pub mod c_map_exploration_info;
pub mod c_merchant_frame;
pub(crate) mod c_minimap_quest_blob;
pub(crate) mod c_minimap_tracking;
#[cfg(not(feature = "client-wrath"))]
mod c_mount_item;
pub(crate) mod c_mount_spell_lookup;
pub mod c_mythic_plus;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub mod c_mythic_plus_calendar;
#[cfg(any(
    feature = "nameplate-configuration",
    feature = "nameplate-hit-test-insets"
))]
pub(crate) mod c_nameplate_manager;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod c_navigation;
pub mod c_neighborhood_initiative;
#[cfg(modern_retail_api)]
pub(crate) mod c_obliterum;
pub mod c_paper_doll_info;
pub mod c_party_info;
pub(crate) mod c_perks_categories;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_perks_program;
#[cfg(not(feature = "client-wrath"))]
pub mod c_pet_battles;
#[cfg(modern_retail_api)]
pub mod c_pet_forever;
pub(crate) mod c_pet_item;
pub(crate) mod c_pet_journal;
pub mod c_pet_journal_hover;
pub(crate) mod c_pet_talent_tree;
pub mod c_photo_sharing;
pub mod c_ping_secure;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub mod c_player_choice;
pub(crate) mod c_player_info_guid;
pub(crate) mod c_player_info_name_policy;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_player_info_travelers_log;
pub mod c_player_interaction_manager;
mod c_player_inventory_visibility;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_player_mentorship;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod c_prey;
#[cfg(feature = "profession-spec-paths")]
pub(crate) mod c_prof_specs_get_children_for_path;
#[cfg(feature = "profession-spec-paths")]
pub(crate) mod c_prof_specs_path_queries;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod c_prof_specs_presentation;
pub(crate) mod c_prof_specs_reminders;
pub(crate) mod c_prof_specs_skill_lines;
pub(crate) mod c_prof_specs_tab_state;
pub mod c_pvp;
#[cfg(not(feature = "client-wrath"))]
pub mod c_pvp_crowd_control;
pub mod c_quest_hub;
pub mod c_quest_info_system;
pub mod c_quest_log;
pub(crate) mod c_quest_log_watches;
pub mod c_quest_offer;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_quest_session;
pub(crate) mod c_scrapping_machine;
pub mod c_shared_character_services;
pub(crate) mod c_soulbind_tree;
pub mod c_super_track;
#[cfg(feature = "client-wowforever")]
pub(crate) mod c_swing_timer;
#[cfg(modern_retail_api)]
pub(crate) mod c_system_visibility_manager;
#[cfg(modern_retail_api)]
pub mod c_talking_head;
pub(crate) mod c_taxi_map;
pub(crate) mod challenge_run;
pub(crate) mod chat_channel_observations;
#[cfg(not(feature = "client-wrath"))]
mod chat_channel_settings;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod chat_lines;
#[cfg(chat_lockdown_api)]
pub(crate) mod chat_messaging_lockdown;
#[cfg(not(modern_retail_api))]
pub(crate) mod classic_tracking;
pub(crate) mod collection_name_search;
pub mod combat_log_history;
pub(crate) mod container_item_queries;
pub mod container_preferences;
pub mod container_purchase;
pub(crate) mod container_purchase_args;
pub mod container_quest;
pub(crate) mod container_socketing;
pub mod engraving_inputs;
pub mod external_event_url;
#[cfg(feature = "client-wowforever")]
mod forever_outfits;
pub mod forever_startup;
#[cfg(feature = "garrison-host-inputs")]
mod garrison_spell_targets;
pub(crate) mod gem_socketing;
pub mod generic_widget_display;
#[cfg(community_api)]
pub(crate) mod guild_achievements;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod guild_bank_capability;
pub(crate) mod guild_rank_order;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod guild_trade_skills;
pub(crate) mod level_link;
pub(crate) mod lfg_dungeon_catalog;
pub(crate) mod lfg_languages;
pub(crate) mod lfg_role_check;
mod lfr_availability;
pub mod modified_instance;
pub mod perks_activities;
pub(crate) mod pet_orders;
pub mod profession_spec_inputs;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pvp_match_type;
pub(crate) mod quest_map_observations;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod raid_subgroups;
pub mod ranged_slot;
pub(crate) mod retained_chat_lines;
#[cfg(modern_retail_api)]
pub(crate) mod startup_service_observations;
mod transmog_custom_set_import;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_debug_window;
pub(crate) use lfr_availability::stock_lfr_availability;
#[cfg(all(test, feature = "client-wowforever"))]
mod forever_lib_baseline_tests;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod outfit_entry;
mod scenario_finder_availability;
pub mod store_public_eligibility;
pub mod transmog_availability;
pub use c_quest_log_watches::QuestWatchType;
pub(crate) use c_quest_log_watches::seed_quest_watch_types;
pub(crate) mod addon_message_prefixes;
mod c_cvar_info;
#[cfg(feature = "garrison-host-inputs")]
mod c_garrison_combat_log_spell;
pub mod c_recent_allies;
pub mod c_report_system;
pub mod c_reputation;
pub(crate) mod c_roleset;
pub mod c_scenario_info;
pub mod c_secrets;
pub mod c_settings_util;
pub mod c_social;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_social_queue;
pub(crate) mod c_social_restrictions;
pub(crate) mod c_social_ui;
pub mod c_sound;
pub mod c_spec;
pub(crate) mod c_spectating_ui;
pub mod c_spell;
pub(crate) mod c_spell_activation_overlay;
pub mod c_spell_book;
#[cfg(feature = "spell-classification-queries")]
pub mod c_spell_classification;
#[cfg(any(feature = "retail-12-0-0", spell_display_api))]
pub(crate) mod c_spell_counts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_spell_deadly_debuff;
pub mod c_spell_diminish;
pub mod c_stable_info;
pub mod c_store_glue;
mod c_store_secure;
mod c_store_secure_catalog;
mod c_store_secure_vas;
pub mod c_string_util;
mod c_string_util_decimal;
pub mod c_summon_info;
pub mod c_texture;
pub(crate) mod c_tooltip_info_aura_instance;
pub(crate) mod c_tooltip_info_indexed_aura;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_tooltip_info_item_context;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod c_tooltip_info_pvp_talent;
pub(crate) mod c_tooltip_info_socketed_relic;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_tooltip_info_spell_mount;
pub(crate) mod c_trade_info;
pub(crate) mod c_trade_skill_cooldown;
pub mod c_trade_skill_crafting_ui;
pub(crate) mod c_trade_skill_favorites;
pub(crate) mod c_trade_skill_filter;
pub(crate) mod c_trade_skill_first_craft;
pub(crate) mod c_trade_skill_profession_info;
pub mod c_trade_skill_quality;
mod c_trade_skill_source;
pub(crate) mod c_trait_system;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_faction_catalog;
#[cfg(classic_client_api)]
pub(crate) mod mists_r88ah;
#[cfg(classic_client_api)]
pub(crate) mod mists_r88ai;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_reputation;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_reputation_list;
pub(crate) mod reputation_admin;
pub mod reputation_model;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) mod secure_transfer;
pub(crate) mod spell_overrides;
#[cfg(modern_retail_api)]
pub mod spell_reagent_inventory;
pub mod store_catalog_model;
pub mod store_glue_model;
pub mod store_guid;
pub mod store_vas_model;
pub(crate) mod target_spell;
#[cfg(modern_retail_api)]
pub(crate) mod trait_currency_reset;
#[cfg(vanilla_client_api)]
pub(crate) mod vanilla_reputation;
// The pinned TransmogItemsDocumentation.lua declares this model on Mists, Era,
// Anniversary and Forever, in addition to the Retail API epochs.
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) mod c_transmog_collection;
mod c_transmog_latest;
pub(crate) mod c_voice_chat_activity;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_channels;
pub mod c_voice_chat_devices;
pub(crate) mod c_voice_chat_login;
pub(crate) mod c_voice_chat_remote_voices;
mod c_voice_chat_settings;
pub use c_voice_chat_settings::forever::VoiceSession;
pub(crate) use c_voice_chat_settings::forever::project_forever_voice_channel;
#[cfg(not(feature = "client-wrath"))]
mod c_voice_chat_volume;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod chat_decoration;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_expressions;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) mod class_talent_commands;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod class_talent_commit;
#[cfg(modern_retail_api)]
pub(crate) mod class_talent_configs;
#[cfg(modern_retail_api)]
pub(crate) mod class_talent_load;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod class_talent_save;
mod club_changes;
mod club_chat_channels;
mod club_inputs;
mod club_members;
pub mod club_model;
pub mod club_self_invitations;
mod club_settings;
mod club_tickets;
mod club_unread;
pub(crate) mod crafting_execution;
pub(crate) mod crafting_input;
pub(crate) mod crafting_plan;
pub mod crafting_reagents;
pub(crate) mod crafting_tables;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use crafting_tables::trade_skill_submissions::{CraftTarget, RespecDecision};
pub(crate) mod cvar_combat_policy;
pub(crate) mod encoding_util;
#[cfg(feature = "retail-12-0-5")]
pub mod equipment_set_command;
pub(crate) mod equipment_set_locks;
#[cfg(any(feature = "retail-12-0-7", feature = "housing-room-queries"))]
pub(crate) mod patch_12_0_7_inputs;
pub(crate) mod socket_types;
pub(crate) mod spell_affordability;
mod spell_cooldown_output;
pub mod spell_tooltip;
pub(crate) mod spell_tooltip_cooldown;
pub(crate) mod spell_tooltip_cost;
#[cfg(test)]
mod spell_tooltip_cost_tests;
#[cfg(feature = "client-mists")]
pub(crate) mod talent_clear;
pub(crate) mod talent_spell;
pub use talent_spell::spell_id_for_talent;
pub(crate) mod aura_cancellation;
pub(crate) mod unit_aura_access;
#[cfg(modern_retail_api)]
pub(crate) mod unit_comparison;
pub mod url_texture_inputs;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub use c_transmog_collection::IllusionInfo;
pub mod c_achievement_telemetry;
pub(crate) mod c_color_overrides;
pub use c_color_overrides::{load_color_overrides, save_color_overrides};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_end_of_match_ui;
#[cfg(modern_retail_api)]
pub mod c_live_event;
pub mod c_social_contract_glue;
#[cfg(feature = "maw-power-model")]
pub mod c_spell_maw_powers;
pub(crate) mod c_timerunning_ui;
#[cfg(collections_api)]
pub(crate) mod c_toy_box_filters;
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
pub(crate) mod c_ui;
pub(crate) mod c_ui_color;
pub mod c_ui_file_asset;
#[cfg(modern_retail_api)]
mod c_unavailable_services;
#[cfg(any(feature = "unit-aura-queries", classic_client_api))]
pub(crate) mod c_unit_aura_altered_form;
pub mod c_unit_aura_classification;
#[cfg(feature = "unit-aura-queries")]
pub mod c_unit_aura_cooldown_spells;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_unit_aura_dispel_color;
#[cfg(feature = "unit-aura-queries")]
pub(crate) mod c_unit_aura_display_count;
#[cfg(feature = "unit-aura-queries")]
pub(crate) mod c_unit_aura_filter_query;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_unit_aura_index_queries;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_unit_aura_slot_enumeration;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod c_unit_aura_slot_query;
#[cfg(feature = "unit-aura-queries")]
pub(crate) mod c_unit_aura_spell_queries;
#[cfg(feature = "aura-instance-enumeration")]
pub mod c_unit_auras;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod c_voice_chat_speak;
pub(crate) mod c_weather;
pub mod c_weekly_rewards;
pub mod c_widget;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod c_wow_survey;
pub mod c_wow_token_glue;
pub mod c_wow_token_public;
pub mod c_wow_token_ui;
pub mod c_wowtoken_secure;
pub mod c_xml_util;
pub(crate) mod c_zone_ability_icon;
pub mod charge_state;
pub(crate) mod container_inventory;
pub(crate) mod cooldown_duration;
pub(crate) mod cursor_hold;
pub(crate) mod cursor_return;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod default_zone_channels;
pub(crate) mod duration_clock;
pub(crate) mod duration_text_binding;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod intl_native;
pub(crate) mod item_count;
pub mod item_location;
pub mod item_spell;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) mod item_stats;
pub mod item_upgrade_eligibility;
pub(crate) mod item_upgrade_preview;
pub(crate) mod luaobject;
pub mod merchant_repair;
pub(crate) mod new_items;
pub(crate) mod owned_stock;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use item_stats::ItemStatsState;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) mod item_set_bonuses;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use item_set_bonuses::ItemSetBonuses;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
mod c_ping_cooldown;
pub use c_ping_secure::PingCooldownInterval;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
mod c_ping_texture_kits;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use c_ping_texture_kits::PingTextureKits;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use c_ping_texture_kits::register_admin as register_ping_defaults_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use c_ping_texture_kits::{PingDefaultOption, PingDefaultOptions};
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
mod c_cvar_readiness;
pub mod c_loss_of_control;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_class_trainer;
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
mod combat_audio_enabled;
pub(crate) mod combat_audio_spec_setting_enum;
#[cfg(not(feature = "client-wrath"))]
mod combat_audio_throttle;
#[cfg(feature = "client-mists")]
pub mod legacy_spell_book;
#[cfg(modern_retail_api)]
pub(crate) mod legacy_talent_tiers;
pub(crate) mod loss_of_control;
#[cfg(any(
    feature = "retail-12-1-0",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) mod map_difficulty;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_glyphs;
#[cfg(feature = "client-mists")]
pub(crate) mod mists_talents;
#[cfg(feature = "native-duration-formatting")]
pub(crate) mod native_icu;
pub(crate) mod numeric_formatter;
#[cfg(any(
    feature = "numeric-rule-formatters",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod numeric_rule_formatter;
pub(crate) mod on_update_modes;
#[cfg(feature = "retail-12-0-5")]
pub(crate) mod patch_12_0_5_enums;
pub mod permanent_shims;
pub mod private_aura_anchors;
pub(crate) mod private_aura_callbacks;
pub mod private_aura_data;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod private_aura_sounds;
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub mod profession_catalog;
pub(crate) mod ptr_edit_mode_enums;
pub(crate) mod seconds_formatter;
#[cfg(feature = "base-spell-relationships")]
pub mod spell_base;
#[cfg(feature = "timed-signal-maps")]
pub mod timed_signal_map;
pub(crate) mod tooltip_getter_args;
#[cfg(feature = "retail-12-0-5")]
pub mod tooltip_item_context;
#[cfg(all(test, any(feature = "client-era", feature = "client-anniversary")))]
mod vanilla_tables_tests;
#[cfg(feature = "retail-12-0-5")]
pub use tooltip_item_context::ItemTooltipContext;
pub mod weapon_enchants;
pub mod world_loot_object;

#[cfg(modern_retail_api)]
pub mod c_game_pad;
pub(crate) mod c_game_pad_retail;
#[cfg(ptr_forever_api)]
pub(crate) mod c_gamepad_ui;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_edit_mode_enums;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_finite_constants;
#[cfg(ptr_forever_api)]
pub(crate) mod forever_tutorial_and_names;
#[cfg(modern_retail_api)]
pub(crate) mod gamepad_configuration;
#[cfg(modern_retail_api)]
pub(crate) mod gamepad_runtime;
mod voice_provider_enum;

pub(crate) mod c_tts_settings;
pub(crate) mod helpers;
pub(crate) mod number_argument;
mod secure_publication;
mod secure_publication_data;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use helpers::bad_argument;
pub(crate) use helpers::parse_numeric_string;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use helpers::read_untainted_signed32;
#[cfg(any(feature = "client-retail", feature = "retail-12-0-5"))]
pub(crate) use helpers::read_untainted_signed32_argument;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use helpers::{read_untainted_string_argument, read_untainted_truthy_argument};
#[cfg(feature = "retail-12-0-0")]
mod patch_retired_members;
#[cfg(feature = "retail-12-0-0")]
pub(crate) use patch_retired_members::RETIRED_4_0_1_GLOBALS;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use patch_retired_members::mark_retail_table_util_retirement;
mod registration;
mod reserved_chat_windows;
pub(crate) mod restricted_actions;

#[cfg(feature = "aura-instance-enumeration")]
pub(crate) use helpers::ensure_paired_table_field;
pub(crate) use helpers::{
    ensure_enum_table, ensure_global_table, ensure_namespace, ensure_namespace_table_field,
    ensure_secure_namespace, global_val, mark_namespace_keys_removed,
    register_namespace_function_with_flags, register_namespace_value_with_flags,
    register_namespace_values_with_flags, register_unknown_namespace_function, set_global_val,
    set_namespace_member,
};
pub use permanent_shims::c_map_api;
pub(crate) use registration::{
    register_character_progression_tables, register_interaction_tables, register_item_power_tables,
    register_map_environment_tables, register_map_prefix_tables, register_nameplate_tables,
    register_spell_and_widget_tables,
};
pub(crate) use secure_publication::{
    prepare_verified_string_library_copy, publish_verified_secure_namespace_members,
    register_global_function_from_r88y, register_global_function_if_missing_from_r88y,
    register_namespace_function_from_r88y, separate_flag3_destination_function_object,
    verified_r88y_flag,
};

use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn update_screen_registration(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    c_live_event::update_screen_registration(state)?;
    #[cfg(feature = "client-wowforever")]
    game_mode_display::mode_selection::update_screen_registration(state)?;
    #[cfg(feature = "client-mists")]
    c_black_market::update_screen_registration(state)?;
    c_character_creation_trial_boost::update_screen_registration(state)
}

fn supports_super_tracking() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub(crate) fn register_utility_bootstrap_tables(state: &mut LuaState) -> LuaResult<()> {
    color_conversions::register(state)?;
    register_core_utility_tables(state)?;
    register_world_utility_tables(state)?;
    register_runtime_utility_tables(state)?;
    register_remaining_utility_tables(state)
}

fn register_core_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_observation_query_tables(state)?;
    #[cfg(collections_api)]
    collection_observation::register(state)?;
    c_cvar_info::register(state)?;
    c_engraving::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_lore_text::register(state)?;
    c_social_restrictions::register(state)?;
    c_social_ui::register(state)?;
    restricted_actions::register(state)?;
    c_loot::register(state)?;
    c_mail::register(state)?;
    c_loot_history::register_c_loot_history(state)?;
    #[cfg(classic_client_api)]
    classic_loot_history::register(state)?;
    c_date_and_time::register(state)?;
    register_chat_utility_tables(state)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    c_navigation::register(state)?;
    c_weather::register(state)?;
    if supports_super_tracking() {
        world_loot_object::register(state)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    combat_audio_throttle::register(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    c_cvar_readiness::register(state)?;
    c_achievement_info_relations::register(state)?;
    Ok(())
}

fn register_chat_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    c_chat_info::register(state)?;
    #[cfg(chat_lockdown_api)]
    chat_messaging_lockdown::register(state)?;
    let namespace = ensure_namespace(state, "C_ChatInfo")?;
    chat_channel_observations::register(state, namespace)?;
    reserved_chat_windows::register(state, namespace)?;
    retained_chat_lines::register(state, namespace)?;
    #[cfg(not(feature = "client-wrath"))]
    {
        chat_lines::register(state, namespace)?;
        chat_channel_settings::register(state, namespace)?;
    }
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        addon_message_prefixes::register(state)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_observation_query_tables(state: &mut LuaState) -> LuaResult<()> {
    c_friend_list::register_legacy_mode(state)?;
    c_player_mentorship::register(state)?;
    scenario_observations::register(state)?;
    auction_result_reads::register(state)?;
    c_transmog_collection::register_filter_aggregates(state)?;
    Ok(())
}

fn register_world_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(community_api)]
    guild_achievements::register(state)?;
    #[cfg(not(feature = "client-wrath"))]
    pvp_match_type::register(state)?;
    c_minimap_tracking::register(state)?;
    #[cfg(not(modern_retail_api))]
    classic_tracking::register(state)?;
    c_calendar::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_behavioral_messaging::register(state)?;
    register_profile_world_tables(state)?;
    if supports_super_tracking() {
        c_quest_log::register(state)?;
        c_super_track::register(state)?;
    }
    #[cfg(classic_client_api)]
    c_super_track::register_classic_globals(state)?;
    Ok(())
}

fn register_profile_world_tables(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        c_timerunning_ui::register(state)?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        c_campaign_info::register(state)?;
    }
    Ok(())
}

fn register_runtime_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    guild_trade_skills::register(state)?;
    #[cfg(modern_retail_api)]
    startup_service_observations::register(state)?;
    account_preferred_play::register(state)?;
    #[cfg(modern_retail_api)]
    c_garrison_damage_classes::register(state)?;
    #[cfg(modern_retail_api)]
    {
        c_garrison_adventures::register(state)?;
        c_level_squish::register(state)?;
        c_system_visibility_manager::register(state)?;
        c_unavailable_services::register(state)?;
        modern_retail_functions::register(state)?;
        legacy_talent_globals::register(state)?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_garrison_trade_skill::register(state)?;
    #[cfg(feature = "garrison-host-inputs")]
    {
        c_garrison_landing_page::register(state)?;
        c_garrison_follower_xp::register(state)?;
        c_garrison_combat_log_spell::register(state)?;
        c_garrison_followers::register(state)?;
        c_garrison_missions::register(state)?;
        c_garrison_shipments::register(state)?;
        c_garrison_trees::register(state)?;
        garrison_spell_targets::register(state)?;
    }
    c_damage_meter::register(state)?;
    c_encounter_timeline::register(state)?;
    c_intl::register(state)?;
    #[cfg(feature = "aura-containers")]
    c_aura_container_util::register(state)?;
    #[cfg(modern_retail_api)]
    c_secrets::register(state)?;
    Ok(())
}

fn register_remaining_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    register_specialization_and_model_tables(state)?;
    register_glue_and_display_tables(state)?;
    #[cfg(feature = "retail-12-0-0")]
    patch_retired_members::mark_retired_members(state)?;
    register_auxiliary_utility_tables(state)
}

fn register_specialization_and_model_tables(state: &mut LuaState) -> LuaResult<()> {
    c_spec::register_c_specialization_info(state)?;
    permanent_shims::c_model_info::register_c_model_info(state)?;
    Ok(())
}

fn register_glue_and_display_tables(state: &mut LuaState) -> LuaResult<()> {
    c_glue::register_c_glue(state)?;
    c_login::register_c_login(state)?;
    #[cfg(feature = "retail-12-1-5")]
    c_cinematic_list::register(state)?;
    video_capabilities::register(state)?;
    video_window::register(state)?;
    video_texture_capability::register(state)?;
    credits::register(state)?;
    c_district_utils::register_ptr_game_surface(state)?;
    c_character_creation_naming::register(state)?;
    c_character_creation_trial_boost::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_character_creation::register_creation_restrictions(state)?;
    c_ui::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_client_scene::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_quest_session::register(state)?;
    c_instance_leaver::register(state)?;
    permanent_shims::c_ui::register_c_ui(state)
}

fn register_auxiliary_utility_tables(state: &mut LuaState) -> LuaResult<()> {
    register_token_texture_xml_tables(state)
}

fn register_token_texture_xml_tables(state: &mut LuaState) -> LuaResult<()> {
    c_string_util::register_c_string_util(state)?;
    c_string_util_decimal::register_escape_decimal_non_printables(state)?;
    c_pvp::register_c_pvp_surface(state)?;
    c_death_info::register(state)?;
    c_ping_secure::register_c_ping_secure_surface(state)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    c_ping_cooldown::register(state)?;
    #[cfg(feature = "retail-12-0-0")]
    c_ping_texture_kits::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_ping_texture_kits::register_default_options(state)?;
    c_wowtoken_secure::register_c_wowtoken_secure(state)?;
    c_wow_token_public::register_c_wow_token_public(state)?;
    c_wow_token_ui::register(state)?;
    c_texture::register_c_texture(state)?;
    c_ui_file_asset::register_c_ui_file_asset(state)?;
    c_xml_util::register_c_xml_util(state)
}

pub mod lfg_reward_writer;

#[cfg(not(feature = "client-wrath"))]
pub mod pet_battle_runtime_model;

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_queue;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod pet_battle_effects;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_runtime;
#[cfg(not(feature = "client-wrath"))]
mod pet_battle_runtime_queries;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_battle_stats;

#[cfg(not(feature = "client-wrath"))]
mod pet_battle_type_chart;

pub(crate) mod lfg_proposal_catalog;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
mod forever_api_gaps_29_tests;

#[cfg(all(test, feature = "client-wowforever"))]
mod forever_api_gaps_30_tests;

#[cfg(all(test, feature = "client-wowforever"))]
mod forever_api_gaps_31_tests;
