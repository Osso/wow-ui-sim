// Written by `cargo xtask test-shards`. Do not edit.

// Each target uses only a part of `common`. Remove this when `common` is a library crate.
#![allow(dead_code, unused_imports)]

#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

#[macro_use]
#[path = "../common/mod.rs"]
pub mod common;

#[path = "../common/quest_scenario.rs"]
mod quest_scenario;

#[path = "../achievement_eligible_tracker.rs"]
mod achievement_eligible_tracker;

#[path = "../achievements_api.rs"]
mod achievements_api;

#[path = "../action_bar_keyring_capability.rs"]
mod action_bar_keyring_capability;

#[path = "../action_bar_membership.rs"]
mod action_bar_membership;

#[path = "../actor_set_model_by_creature_display_id.rs"]
mod actor_set_model_by_creature_display_id;

#[path = "../addon_import.rs"]
mod addon_import;

#[cfg(feature = "optional-tests")]
#[path = "../addon_loading_perf.rs"]
mod addon_loading_perf;

#[path = "../addon_local_table.rs"]
mod addon_local_table;

#[cfg(feature = "optional-tests")]
#[path = "../addon_metadata_lookup_perf.rs"]
mod addon_metadata_lookup_perf;

#[path = "../addon_nil_symbol_report.rs"]
mod addon_nil_symbol_report;

#[path = "../admin_combat_api.rs"]
mod admin_combat_api;

#[path = "../admin_spec_talent_api.rs"]
mod admin_spec_talent_api;

#[path = "../allied_race_global_strings.rs"]
mod allied_race_global_strings;

#[path = "../animation_group.rs"]
mod animation_group;

#[path = "../animation_object_type.rs"]
mod animation_object_type;

#[path = "../animation_own_state.rs"]
mod animation_own_state;

#[path = "../api_gaps38_club_order.rs"]
mod api_gaps38_club_order;

#[path = "../api_gaps38_party_restriction.rs"]
mod api_gaps38_party_restriction;

#[path = "../api_gaps38_recraft_learned.rs"]
mod api_gaps38_recraft_learned;

#[path = "../api_gaps_48_consumers.rs"]
mod api_gaps_48_consumers;

#[path = "../assertsafe.rs"]
mod assertsafe;

#[path = "../aura_access_predicate_report.rs"]
mod aura_access_predicate_report;

#[path = "../aura_container_util.rs"]
mod aura_container_util;

#[path = "../aura_duration_object.rs"]
mod aura_duration_object;

#[path = "../aura_instance_ids.rs"]
mod aura_instance_ids;

#[path = "../batch3_wrath_minimap.rs"]
mod batch3_wrath_minimap;

#[path = "../battle_net_forever_features.rs"]
mod battle_net_forever_features;

#[path = "../battleground_enlistment.rs"]
mod battleground_enlistment;

#[path = "../blizzard_auction_house_commodity_purchase.rs"]
mod blizzard_auction_house_commodity_purchase;

#[path = "../blizzard_auction_house_event_registrations.rs"]
mod blizzard_auction_house_event_registrations;

#[path = "../blizzard_auction_house_place_bid.rs"]
mod blizzard_auction_house_place_bid;

#[path = "../blizzard_auction_house_post_item.rs"]
mod blizzard_auction_house_post_item;

#[path = "../blizzard_auction_house_wow_token.rs"]
mod blizzard_auction_house_wow_token;

#[path = "../blizzard_auth_challenge_ui_key.rs"]
mod blizzard_auth_challenge_ui_key;

#[path = "../blizzard_auto_complete_arrow.rs"]
mod blizzard_auto_complete_arrow;

#[path = "../blizzard_auto_complete_attach_above_below.rs"]
mod blizzard_auto_complete_attach_above_below;

#[path = "../blizzard_auto_complete_globals.rs"]
mod blizzard_auto_complete_globals;

#[path = "../blizzard_auto_complete_handlers.rs"]
mod blizzard_auto_complete_handlers;

#[path = "../blizzard_auto_complete_popup_list_clear.rs"]
mod blizzard_auto_complete_popup_list_clear;

#[path = "../blizzard_auto_complete_popup_list_onload.rs"]
mod blizzard_auto_complete_popup_list_onload;

#[path = "../blizzard_auto_complete_popup_list_row_highlight.rs"]
mod blizzard_auto_complete_popup_list_row_highlight;

#[path = "../blizzard_auto_complete_popup_list_templates.rs"]
mod blizzard_auto_complete_popup_list_templates;

#[path = "../blizzard_auto_complete_update_empty_text.rs"]
mod blizzard_auto_complete_update_empty_text;

#[path = "../blizzard_azerite_essence_ui_mixins_exposed.rs"]
mod blizzard_azerite_essence_ui_mixins_exposed;

#[path = "../blizzard_azerite_essence_ui_setup_milestones.rs"]
mod blizzard_azerite_essence_ui_setup_milestones;

#[path = "../blizzard_azerite_respec_ui_events_registered.rs"]
mod blizzard_azerite_respec_ui_events_registered;

#[path = "../blizzard_azerite_respec_ui_item_slot_tooltip_routes.rs"]
mod blizzard_azerite_respec_ui_item_slot_tooltip_routes;

#[path = "../blizzard_boost_tutorial_loads.rs"]
mod blizzard_boost_tutorial_loads;

#[path = "../blizzard_catalog_shop_shared_templates_loads.rs"]
mod blizzard_catalog_shop_shared_templates_loads;

#[path = "../blizzard_character_select_nav_bar_loads.rs"]
mod blizzard_character_select_nav_bar_loads;

#[path = "../blizzard_chat_frame_base_loads.rs"]
mod blizzard_chat_frame_base_loads;

#[path = "../blizzard_class_menu_loads.rs"]
mod blizzard_class_menu_loads;

#[path = "../blizzard_colors_loads.rs"]
mod blizzard_colors_loads;

#[path = "../blizzard_command_line_util_loads.rs"]
mod blizzard_command_line_util_loads;

#[path = "../blizzard_compact_raid_frames_loads.rs"]
mod blizzard_compact_raid_frames_loads;

#[path = "../blizzard_covenant_callings_loads.rs"]
mod blizzard_covenant_callings_loads;

#[path = "../blizzard_end_of_match_ui_loads.rs"]
mod blizzard_end_of_match_ui_loads;

#[path = "../blizzard_frame_effects_loads.rs"]
mod blizzard_frame_effects_loads;

#[path = "../blizzard_framerate_frame_loads.rs"]
mod blizzard_framerate_frame_loads;

#[path = "../blizzard_game_menu_loads.rs"]
mod blizzard_game_menu_loads;

#[path = "../blizzard_glue_saved_variables_loads.rs"]
mod blizzard_glue_saved_variables_loads;

#[path = "../blizzard_guild_bank_ui_loads.rs"]
mod blizzard_guild_bank_ui_loads;

#[path = "../blizzard_help_plate_loads.rs"]
mod blizzard_help_plate_loads;

#[path = "../blizzard_housing_bulletin_board_loads.rs"]
mod blizzard_housing_bulletin_board_loads;

#[path = "../blizzard_housing_house_settings_loads.rs"]
mod blizzard_housing_house_settings_loads;

#[path = "../blizzard_inspect_ui_loads.rs"]
mod blizzard_inspect_ui_loads;

#[path = "../blizzard_islands_party_pose_ui_loads.rs"]
mod blizzard_islands_party_pose_ui_loads;

#[path = "../blizzard_item_upgrade_ui_loads.rs"]
mod blizzard_item_upgrade_ui_loads;

#[path = "../blizzard_login_warning_dialogs_loads.rs"]
mod blizzard_login_warning_dialogs_loads;

#[path = "../blizzard_loot_history_loads.rs"]
mod blizzard_loot_history_loads;

#[path = "../blizzard_macro_ui_loads.rs"]
mod blizzard_macro_ui_loads;

#[path = "../blizzard_mirror_timer_loads.rs"]
mod blizzard_mirror_timer_loads;

#[path = "../blizzard_paged_content_loads.rs"]
mod blizzard_paged_content_loads;

#[path = "../blizzard_professions_templates_loads.rs"]
mod blizzard_professions_templates_loads;

#[path = "../blizzard_quest_navigation_loads.rs"]
mod blizzard_quest_navigation_loads;

#[path = "../blizzard_quick_join_loads.rs"]
mod blizzard_quick_join_loads;

#[path = "../blizzard_remix_artifact_tutorial_ui_loads.rs"]
mod blizzard_remix_artifact_tutorial_ui_loads;

#[path = "../blizzard_report_frame_shared_loads.rs"]
mod blizzard_report_frame_shared_loads;

#[path = "../blizzard_social_toast_loads.rs"]
mod blizzard_social_toast_loads;

#[path = "../blizzard_stable_ui_loads.rs"]
mod blizzard_stable_ui_loads;

#[path = "../blizzard_talent_ui_loads.rs"]
mod blizzard_talent_ui_loads;

#[path = "../blizzard_time_manager_loads.rs"]
mod blizzard_time_manager_loads;

#[path = "../blizzard_torghast_level_picker_loads.rs"]
mod blizzard_torghast_level_picker_loads;

#[path = "../blizzard_ui_blizzard_addonlist.rs"]
mod blizzard_ui_blizzard_addonlist;

#[path = "../blizzard_ui_blizzard_animadiversionui.rs"]
mod blizzard_ui_blizzard_animadiversionui;

#[path = "../blizzard_ui_blizzard_apidocumentation.rs"]
mod blizzard_ui_blizzard_apidocumentation;

#[path = "../blizzard_ui_parent_loads.rs"]
mod blizzard_ui_parent_loads;

#[path = "../blizzard_voice_toggle_button_loads.rs"]
mod blizzard_voice_toggle_button_loads;

#[path = "../break_up_large_numbers.rs"]
mod break_up_large_numbers;

#[cfg(feature = "optional-tests")]
#[path = "../buff_aura_onupdate_perf.rs"]
mod buff_aura_onupdate_perf;

#[path = "../button_state_textures.rs"]
mod button_state_textures;

#[path = "../c11_message_access.rs"]
mod c11_message_access;

#[path = "../c_area_poi_probes.rs"]
mod c_area_poi_probes;

#[path = "../c_auction_house_commodity_search.rs"]
mod c_auction_house_commodity_search;

#[path = "../c_auto_complete_probes.rs"]
mod c_auto_complete_probes;

#[path = "../c_azerite_item_globals.rs"]
mod c_azerite_item_globals;

#[path = "../c_club_probes.rs"]
mod c_club_probes;

#[path = "../c_garrison_talents.rs"]
mod c_garrison_talents;

#[path = "../c_glyph_globals.rs"]
mod c_glyph_globals;

#[path = "../c_item_socket_info_is_artifact_relic_item.rs"]
mod c_item_socket_info_is_artifact_relic_item;

#[path = "../c_journal_defaults_probes.rs"]
mod c_journal_defaults_probes;

#[path = "../c_mythic_plus_probes.rs"]
mod c_mythic_plus_probes;

#[path = "../c_small_probes.rs"]
mod c_small_probes;

#[path = "../c_social_probes.rs"]
mod c_social_probes;

#[path = "../c_system_api.rs"]
mod c_system_api;

#[path = "../c_talking_head.rs"]
mod c_talking_head;

#[path = "../cached_quest_difficulty_provider.rs"]
mod cached_quest_difficulty_provider;

#[path = "../callstack_height.rs"]
mod callstack_height;

#[path = "../casc_asset_fallback.rs"]
mod casc_asset_fallback;

#[path = "../cf2_house_interior.rs"]
mod cf2_house_interior;

#[path = "../cf2_petbattle_shape_contract.rs"]
mod cf2_petbattle_shape_contract;

#[path = "../cfactory_m2_adapters.rs"]
mod cfactory_m2_adapters;

#[path = "../cfactory_m5_services.rs"]
mod cfactory_m5_services;

#[path = "../cfactory_support.rs"]
mod cfactory_support;

#[path = "../cfactory_t6_services.rs"]
mod cfactory_t6_services;

#[path = "../challenge_run_profile_surface.rs"]
mod challenge_run_profile_surface;

#[path = "../character_create_retire_workarounds_95.rs"]
mod character_create_retire_workarounds_95;

#[path = "../character_creation_customization_rules.rs"]
mod character_creation_customization_rules;

#[path = "../character_creation_publisher.rs"]
mod character_creation_publisher;

#[path = "../chat_frame_startup.rs"]
mod chat_frame_startup;

#[path = "../class_talents_flags.rs"]
mod class_talents_flags;

#[path = "../classic_battlefield_queue.rs"]
mod classic_battlefield_queue;

#[path = "../classic_global_colors.rs"]
mod classic_global_colors;

#[path = "../classic_group_finder_panel.rs"]
mod classic_group_finder_panel;

#[path = "../classic_macros.rs"]
mod classic_macros;

#[path = "../classic_marker_startup.rs"]
mod classic_marker_startup;

#[path = "../classic_native_cvars.rs"]
mod classic_native_cvars;

#[path = "../classic_r10r14.rs"]
mod classic_r10r14;

#[path = "../classic_startup_a.rs"]
mod classic_startup_a;

#[path = "../classic_startup_residuals.rs"]
mod classic_startup_residuals;

#[path = "../classic_tooltip_setters.rs"]
mod classic_tooltip_setters;

#[path = "../classic_tutorial_settings.rs"]
mod classic_tutorial_settings;

#[path = "../click_binding_dispatch.rs"]
mod click_binding_dispatch;

#[path = "../client_item_tables.rs"]
mod client_item_tables;

#[path = "../container_item_durability.rs"]
mod container_item_durability;

#[path = "../container_item_queries.rs"]
mod container_item_queries;

#[path = "../covenant_deposit_consumer.rs"]
mod covenant_deposit_consumer;

#[path = "../crafted_quality_api.rs"]
mod crafted_quality_api;

#[path = "../currency_displayed_indices.rs"]
mod currency_displayed_indices;

#[path = "../currency_unused_mutations.rs"]
mod currency_unused_mutations;

#[path = "../currency_war_mode_bonus.rs"]
mod currency_war_mode_bonus;

#[path = "../currency_watched_mutations.rs"]
mod currency_watched_mutations;

#[path = "../cursor_projection_api.rs"]
mod cursor_projection_api;

#[path = "../debuff_time_color.rs"]
mod debuff_time_color;

#[path = "../dispatcher.rs"]
mod dispatcher;

#[path = "../dungeon_score_rarity.rs"]
mod dungeon_score_rarity;

#[path = "../edit_mode_api.rs"]
mod edit_mode_api;

#[path = "../era_compat_bootstrap.rs"]
mod era_compat_bootstrap;

#[path = "../fontstring_font_inheritance.rs"]
mod fontstring_font_inheritance;

#[path = "../forbidden_aspect_enforcement.rs"]
mod forbidden_aspect_enforcement;

#[path = "../forever_bank_capability.rs"]
mod forever_bank_capability;

#[path = "../forever_currency_cursor.rs"]
mod forever_currency_cursor;

#[path = "../forever_fix_65.rs"]
mod forever_fix_65;

#[path = "../forever_fix_66.rs"]
mod forever_fix_66;

#[path = "../forever_gaps34.rs"]
mod forever_gaps34;

#[path = "../forever_legacy_challenges.rs"]
mod forever_legacy_challenges;

#[path = "../forever_maw_rarity.rs"]
mod forever_maw_rarity;

#[path = "../forever_pet_move_order.rs"]
mod forever_pet_move_order;

#[path = "../forever_spell_item_cooldown.rs"]
mod forever_spell_item_cooldown;

#[path = "../forever_trait_group_display.rs"]
mod forever_trait_group_display;

#[path = "../forever_ui63.rs"]
mod forever_ui63;

#[path = "../forever_visible_ui_12.rs"]
mod forever_visible_ui_12;

#[path = "../forever_visible_ui_16_shared.rs"]
mod forever_visible_ui_16_shared;

#[path = "../frame_event_callbacks.rs"]
mod frame_event_callbacks;

#[path = "../garrison_landing_page_visibility.rs"]
mod garrison_landing_page_visibility;

#[path = "../get_local_game_time.rs"]
mod get_local_game_time;

#[path = "../global_frames.rs"]
mod global_frames;

#[path = "../glue_character_select_bootstrap_boundaries.rs"]
mod glue_character_select_bootstrap_boundaries;

#[path = "../glue_video_texture_capability.rs"]
mod glue_video_texture_capability;

#[path = "../grouped_fixture_threads.rs"]
mod grouped_fixture_threads;

#[path = "../guild_probes.rs"]
mod guild_probes;

#[path = "../guild_tabard_info.rs"]
mod guild_tabard_info;

#[path = "../guild_verbs.rs"]
mod guild_verbs;

#[path = "../house_exterior_attached_decor.rs"]
mod house_exterior_attached_decor;

#[path = "../housing_catalog_aggregates.rs"]
mod housing_catalog_aggregates;

#[path = "../housing_catalog_categories.rs"]
mod housing_catalog_categories;

#[path = "../housing_destroy_entry.rs"]
mod housing_destroy_entry;

#[path = "../insecure_propagator_templates.rs"]
mod insecure_propagator_templates;

#[path = "../intl_forever_publication.rs"]
mod intl_forever_publication;

#[path = "../inventory_verbs.rs"]
mod inventory_verbs;

#[path = "../issue13_defaults.rs"]
mod issue13_defaults;

#[path = "../item_attachments.rs"]
mod item_attachments;

#[path = "../item_range_api.rs"]
mod item_range_api;

#[path = "../item_socket_info.rs"]
mod item_socket_info;

#[path = "../item_spec_derived_api.rs"]
mod item_spec_derived_api;

#[path = "../item_spec_info_api.rs"]
mod item_spec_info_api;

#[path = "../item_spell_chat_consumer.rs"]
mod item_spell_chat_consumer;

#[path = "../item_use_by_name_api.rs"]
mod item_use_by_name_api;

#[cfg(feature = "optional-tests")]
#[path = "../layout_perf.rs"]
mod layout_perf;

#[path = "../lfd_random_globals.rs"]
mod lfd_random_globals;

#[cfg(feature = "optional-tests")]
#[path = "../lfg_panel_perf.rs"]
mod lfg_panel_perf;

#[path = "../lfg_reward_writer.rs"]
mod lfg_reward_writer;

#[path = "../loot_method.rs"]
mod loot_method;

#[path = "../loot_threshold_and_logging.rs"]
mod loot_threshold_and_logging;

#[path = "../lua_error_output_helper.rs"]
mod lua_error_output_helper;

#[cfg(feature = "optional-tests")]
#[path = "../lua_memory_perf.rs"]
mod lua_memory_perf;

#[path = "../mac_options.rs"]
mod mac_options;

#[path = "../macro_getter_consumers.rs"]
mod macro_getter_consumers;

#[path = "../missing_surface_boundaries.rs"]
mod missing_surface_boundaries;

#[path = "../mists_bank_storage_panel.rs"]
mod mists_bank_storage_panel;

#[path = "../mists_combat_log_panel.rs"]
mod mists_combat_log_panel;

#[path = "../mists_craft_ui_panel.rs"]
mod mists_craft_ui_panel;

#[path = "../mists_engraving.rs"]
mod mists_engraving;

#[path = "../mists_lfr_availability.rs"]
mod mists_lfr_availability;

#[path = "../mists_macro_keybindings_panel.rs"]
mod mists_macro_keybindings_panel;

#[path = "../mists_product_choice_compat.rs"]
mod mists_product_choice_compat;

#[path = "../mists_quest_panel.rs"]
mod mists_quest_panel;

#[path = "../mists_r21_currency.rs"]
mod mists_r21_currency;

#[path = "../mists_rune_frame.rs"]
mod mists_rune_frame;

#[path = "../mists_scenario_finder.rs"]
mod mists_scenario_finder;

#[path = "../mists_scenario_minlevel.rs"]
mod mists_scenario_minlevel;

#[path = "../mists_store_commercial_panel.rs"]
mod mists_store_commercial_panel;

#[path = "../mists_windows.rs"]
mod mists_windows;

#[path = "../model_scene_set_reset_callback.rs"]
mod model_scene_set_reset_callback;

#[path = "../neighborhood_invite_preference.rs"]
mod neighborhood_invite_preference;

#[path = "../p1127_binding_contexts.rs"]
mod p1127_binding_contexts;

#[path = "../p1127_invite_preference.rs"]
mod p1127_invite_preference;

#[path = "../p1200_rest.rs"]
mod p1200_rest;

#[path = "../p1200_rest_encounter.rs"]
mod p1200_rest_encounter;

#[path = "../p1200_rest_spell_plate.rs"]
mod p1200_rest_spell_plate;

#[path = "../p1207_housing_floor.rs"]
mod p1207_housing_floor;

#[path = "../p1207_ready_check_auth.rs"]
mod p1207_ready_check_auth;

#[path = "../p1207_world_tier.rs"]
mod p1207_world_tier;

#[path = "../paper_doll_min_item_level.rs"]
mod paper_doll_min_item_level;

#[path = "../party_raid_probes.rs"]
mod party_raid_probes;

#[path = "../patch_10_0_0_publication_sweep.rs"]
mod patch_10_0_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_7_cached_surfaces.rs"]
mod patch_10_0_7_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_7_publication_fixes.rs"]
mod patch_10_0_7_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_7_publication_sweep.rs"]
mod patch_10_1_7_publication_sweep;

#[path = "../patch_10_2_5_cached_surfaces.rs"]
mod patch_10_2_5_cached_surfaces;

#[path = "../patch_11_0_2_cached_surfaces.rs"]
mod patch_11_0_2_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_5_publication_sweep.rs"]
mod patch_11_0_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_2_0_publication_fixes.rs"]
mod patch_11_2_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_prose.rs"]
mod patch_12_0_0_prose;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_extract2.rs"]
mod patch_12_0_1_extract2;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_heal_prediction.rs"]
mod patch_12_0_1_heal_prediction;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_publication_sweep.rs"]
mod patch_12_0_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_duration_clocks.rs"]
mod patch_12_0_7_duration_clocks;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_group_options.rs"]
mod patch_12_1_0_aura_group_options;

#[path = "../patch_12_1_0_deprecated_wrappers.rs"]
mod patch_12_1_0_deprecated_wrappers;

#[path = "../patch_3_3_3_behavior.rs"]
mod patch_3_3_3_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_0_1_publication_sweep.rs"]
mod patch_4_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_0_1_retirements.rs"]
mod patch_4_0_1_retirements;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_1_0_behavior.rs"]
mod patch_5_1_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_3_0_publication_sweep.rs"]
mod patch_5_3_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_0_behavior.rs"]
mod patch_5_4_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_8_publication_sweep.rs"]
mod patch_5_4_8_publication_sweep;

#[path = "../patch_5_5_4_publication_sweep.rs"]
mod patch_5_5_4_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_2_4_behavior.rs"]
mod patch_6_2_4_behavior;

#[path = "../patch_7_3_2_classic_session.rs"]
mod patch_7_3_2_classic_session;

#[path = "../patch_8_0_1_cached_semantics.rs"]
mod patch_8_0_1_cached_semantics;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_0_1_map_coordinates.rs"]
mod patch_8_0_1_map_coordinates;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_0_cached_surfaces.rs"]
mod patch_8_2_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_0_publication_fixes.rs"]
mod patch_8_2_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_0_publication_sweep.rs"]
mod patch_8_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_2_publication_sweep.rs"]
mod patch_9_0_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_5_cached_surfaces.rs"]
mod patch_9_2_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_5_publication_fixes.rs"]
mod patch_9_2_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_7_publication_sweep.rs"]
mod patch_9_2_7_publication_sweep;

#[path = "../pcall_with_env.rs"]
mod pcall_with_env;

#[cfg(feature = "gui")]
#[path = "../perf/addon_loading.rs"]
pub(crate) mod perf_addon_loading;

#[cfg(feature = "gui")]
#[path = "../perf/base_game.rs"]
pub(crate) mod perf_base_game;

#[cfg(feature = "gui")]
#[path = "../perf/cases.rs"]
pub(crate) mod perf_cases;

#[cfg(feature = "gui")]
#[path = "../perf/game_ui.rs"]
pub(crate) mod perf_game_ui;

#[cfg(feature = "optional-tests")]
#[path = "../perf_infra.rs"]
mod perf_infra;

#[cfg(feature = "gui")]
#[path = "../perf/layout.rs"]
pub(crate) mod perf_layout;

#[cfg(feature = "gui")]
#[path = "../perf/lua_memory.rs"]
pub(crate) mod perf_lua_memory;

#[cfg(feature = "gui")]
#[path = "../perf/text.rs"]
pub(crate) mod perf_text;

#[cfg(feature = "gui")]
#[path = "../perf/widget_registry.rs"]
pub(crate) mod perf_widget_registry;

#[path = "../pet_battle_bootstrap_boundaries.rs"]
mod pet_battle_bootstrap_boundaries;

#[path = "../photo_sharing_status.rs"]
mod photo_sharing_status;

#[path = "../plural_words.rs"]
mod plural_words;

#[path = "../protected_anchor_targets.rs"]
mod protected_anchor_targets;

#[path = "../protected_call_kinds.rs"]
mod protected_call_kinds;

#[path = "../protected_globals.rs"]
mod protected_globals;

#[path = "../protected_method_coverage.rs"]
mod protected_method_coverage;

#[path = "../prototype_dialog.rs"]
mod prototype_dialog;

#[path = "../ptr_gamepad_startup.rs"]
mod ptr_gamepad_startup;

#[path = "../ptr_party_lfg_backfill.rs"]
mod ptr_party_lfg_backfill;

#[path = "../ptr_store_override.rs"]
mod ptr_store_override;

#[path = "../ptr_tts_global_strings.rs"]
mod ptr_tts_global_strings;

#[path = "../ptr_unknown_events.rs"]
mod ptr_unknown_events;

#[path = "../quest_accept_confirmation.rs"]
mod quest_accept_confirmation;

#[path = "../recent_allies_state_data.rs"]
mod recent_allies_state_data;

#[path = "../recipe_source_text.rs"]
mod recipe_source_text;

#[path = "../recursive_template.rs"]
mod recursive_template;

#[path = "../register_unit_event_units.rs"]
mod register_unit_event_units;

#[path = "../restricted_actions_state.rs"]
mod restricted_actions_state;

#[path = "../retail_visible_ui_18.rs"]
mod retail_visible_ui_18;

#[path = "../retail_visible_ui_43.rs"]
mod retail_visible_ui_43;

#[path = "../retail_visible_ui_56.rs"]
mod retail_visible_ui_56;

#[path = "../secret_value_security.rs"]
mod secret_value_security;

#[path = "../secrets_publication_queries.rs"]
mod secrets_publication_queries;

#[path = "../secure_helpers_surface.rs"]
mod secure_helpers_surface;

#[path = "../secure_print.rs"]
mod secure_print;

#[path = "../selected_unit_state.rs"]
mod selected_unit_state;

#[path = "../settings_loaded_notification.rs"]
mod settings_loaded_notification;

#[path = "../shared_classic_globals.rs"]
mod shared_classic_globals;

#[path = "../smf_access_id.rs"]
mod smf_access_id;

#[path = "../social_squelch.rs"]
mod social_squelch;

#[path = "../specialization_legacy_defaults.rs"]
mod specialization_legacy_defaults;

#[path = "../spell_base.rs"]
mod spell_base;

#[path = "../spell_book_cooldown_outputs.rs"]
mod spell_book_cooldown_outputs;

#[path = "../spell_maw_powers.rs"]
mod spell_maw_powers;

#[path = "../stable_active_list.rs"]
mod stable_active_list;

#[path = "../startup_api_widgets.rs"]
mod startup_api_widgets;

#[cfg(feature = "optional-tests")]
#[path = "../startup_perf.rs"]
mod startup_perf;

#[path = "../store_public_eligibility.rs"]
mod store_public_eligibility;

#[path = "../store_secure_vas.rs"]
mod store_secure_vas;

#[path = "../string_util_forever_gates.rs"]
mod string_util_forever_gates;

#[path = "../stub_c_transmog_location_ownership.rs"]
mod stub_c_transmog_location_ownership;

#[path = "../system_api.rs"]
mod system_api;

#[path = "../targeting_verbs.rs"]
mod targeting_verbs;

#[path = "../task_quest_interactions.rs"]
mod task_quest_interactions;

#[path = "../template_onload.rs"]
mod template_onload;

#[path = "../test_premade_groups.rs"]
mod test_premade_groups;

#[cfg(feature = "optional-tests")]
#[path = "../text_perf.rs"]
mod text_perf;

#[path = "../texture_set_texture_result.rs"]
mod texture_set_texture_result;

#[path = "../tooltip_326_consumers.rs"]
mod tooltip_326_consumers;

#[path = "../tooltip_bag_child.rs"]
mod tooltip_bag_child;

#[path = "../tooltip_basic.rs"]
mod tooltip_basic;

#[path = "../tooltip_comparison_consumer.rs"]
mod tooltip_comparison_consumer;

#[path = "../tooltip_gc_rooting.rs"]
mod tooltip_gc_rooting;

#[path = "../tooltip_geometry_lane.rs"]
mod tooltip_geometry_lane;

#[path = "../tooltip_hyperlink_r82.rs"]
mod tooltip_hyperlink_r82;

#[path = "../tooltip_item_interaction_item.rs"]
mod tooltip_item_interaction_item;

#[path = "../tooltip_loot_currency.rs"]
mod tooltip_loot_currency;

#[path = "../tooltip_merchant_cost_forever.rs"]
mod tooltip_merchant_cost_forever;

#[path = "../tooltip_money_line.rs"]
mod tooltip_money_line;

#[path = "../tooltip_named_rows.rs"]
mod tooltip_named_rows;

#[path = "../tooltip_outfit_forever.rs"]
mod tooltip_outfit_forever;

#[path = "../tooltip_possession_forever.rs"]
mod tooltip_possession_forever;

#[path = "../tooltip_quest_items.rs"]
mod tooltip_quest_items;

#[path = "../tooltip_quest_party_progress.rs"]
mod tooltip_quest_party_progress;

#[path = "../tooltip_round7.rs"]
mod tooltip_round7;

#[path = "../tooltip_shrink_to_fit_wrapped.rs"]
mod tooltip_shrink_to_fit_wrapped;

#[path = "../trait_entry_tooltip.rs"]
mod trait_entry_tooltip;

#[path = "../transmog_outfit_forever_publication.rs"]
mod transmog_outfit_forever_publication;

#[path = "../ui_fix_67.rs"]
mod ui_fix_67;

#[path = "../ui_fix_68.rs"]
mod ui_fix_68;

#[path = "../ui_visibility_globals.rs"]
mod ui_visibility_globals;

#[path = "../ui_widget_item_display_selector.rs"]
mod ui_widget_item_display_selector;

#[path = "../ui_widget_manager_discrete.rs"]
mod ui_widget_manager_discrete;

#[path = "../ui_widget_manager_state.rs"]
mod ui_widget_manager_state;

#[path = "../ui_widget_scenario_timer.rs"]
mod ui_widget_scenario_timer;

#[path = "../ui_widget_texture_and_text.rs"]
mod ui_widget_texture_and_text;

#[path = "../ui_widget_texture_and_text_row_security.rs"]
mod ui_widget_texture_and_text_row_security;

#[path = "../unit_aura_altered_form.rs"]
mod unit_aura_altered_form;

#[path = "../unit_aura_slot_secret_arguments.rs"]
mod unit_aura_slot_secret_arguments;

#[path = "../unit_exists_vehicle_consumer.rs"]
mod unit_exists_vehicle_consumer;

#[path = "../unit_power_display_mod.rs"]
mod unit_power_display_mod;

#[path = "../visible_ui_17_duel.rs"]
mod visible_ui_17_duel;

#[path = "../visible_ui_pvp_match.rs"]
mod visible_ui_pvp_match;

#[path = "../visible_ui_self_resurrect.rs"]
mod visible_ui_self_resurrect;

#[path = "../voice_audio_devices.rs"]
mod voice_audio_devices;

#[path = "../voice_chat_verbs.rs"]
mod voice_chat_verbs;

#[path = "../voice_settings_access.rs"]
mod voice_settings_access;

#[path = "../widget_methods_model.rs"]
mod widget_methods_model;

#[path = "../widget_methods_model_scene.rs"]
mod widget_methods_model_scene;

#[cfg(feature = "optional-tests")]
#[path = "../widget_registry_perf.rs"]
mod widget_registry_perf;

#[path = "../widgets_b6_c5_binding.rs"]
mod widgets_b6_c5_binding;

#[path = "../widgets_b6_c6.rs"]
mod widgets_b6_c6;

#[path = "../world_map_interaction_close.rs"]
mod world_map_interaction_close;

#[path = "../world_map_onupdate_inventory.rs"]
mod world_map_onupdate_inventory;

#[path = "../wowforever_atlas.rs"]
mod wowforever_atlas;

#[path = "../wowforever_character_panel.rs"]
mod wowforever_character_panel;

#[path = "../wowforever_quest_offer_enrichment.rs"]
mod wowforever_quest_offer_enrichment;

#[path = "../wowforever_table.rs"]
mod wowforever_table;

#[path = "../wowless_anonymous_regions.rs"]
mod wowless_anonymous_regions;

#[path = "../wowless_loader_chunknames.rs"]
mod wowless_loader_chunknames;

#[path = "../wowless_loader_import.rs"]
mod wowless_loader_import;

#[path = "../wowless_lua_warnings.rs"]
mod wowless_lua_warnings;

#[path = "../wowless_system_events.rs"]
mod wowless_system_events;

#[path = "../wowless_uiobjects_b_state.rs"]
mod wowless_uiobjects_b_state;

#[path = "../wrath_battle_net_friends.rs"]
mod wrath_battle_net_friends;

#[path = "../wrath_battlemaster_window.rs"]
mod wrath_battlemaster_window;

#[path = "../wrath_core_labels_real_paths.rs"]
mod wrath_core_labels_real_paths;

#[path = "../wrath_editbox_cursor_flush.rs"]
mod wrath_editbox_cursor_flush;

#[path = "../wrath_gossip_options.rs"]
mod wrath_gossip_options;

#[path = "../wrath_loot_initial.rs"]
mod wrath_loot_initial;

#[path = "../wrath_quest_offer_select.rs"]
mod wrath_quest_offer_select;

#[path = "../wrath_reloadui_12340.rs"]
mod wrath_reloadui_12340;

#[path = "../wrath_spellbook_contract.rs"]
mod wrath_spellbook_contract;

#[path = "../wrath_unit_menu_actions.rs"]
mod wrath_unit_menu_actions;

#[path = "../wrath_unmasked_combatlog.rs"]
mod wrath_unmasked_combatlog;

#[path = "../wrath_weapon_enchants.rs"]
mod wrath_weapon_enchants;

#[path = "../wrath_xml_anchor_targets.rs"]
mod wrath_xml_anchor_targets;

#[path = "../xml_editbox_cursor_binding.rs"]
mod xml_editbox_cursor_binding;

#[path = "../xml_widget_values.rs"]
mod xml_widget_values;

#[path = "../zone_ability_icon.rs"]
mod zone_ability_icon;

#[path = "../zone_position_maps.rs"]
mod zone_position_maps;

#[path = "../zone_text.rs"]
mod zone_text;
