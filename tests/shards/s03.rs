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

#[path = "../account_services.rs"]
mod account_services;

#[path = "../action_text.rs"]
mod action_text;

#[path = "../addon_bindings.rs"]
mod addon_bindings;

#[path = "../addon_startup_surface.rs"]
mod addon_startup_surface;

#[path = "../admin_actionbar_api.rs"]
mod admin_actionbar_api;

#[path = "../admin_auction_house_api.rs"]
mod admin_auction_house_api;

#[path = "../admin_encounter_api.rs"]
mod admin_encounter_api;

#[path = "../admin_movement_api.rs"]
mod admin_movement_api;

#[path = "../admin_vault_api.rs"]
mod admin_vault_api;

#[path = "../adventure_journal.rs"]
mod adventure_journal;

#[path = "../anchor_string_targets.rs"]
mod anchor_string_targets;

#[path = "../animation_on_play.rs"]
mod animation_on_play;

#[path = "../api_gaps_32_favorites.rs"]
mod api_gaps_32_favorites;

#[path = "../api_gaps_32_housing.rs"]
mod api_gaps_32_housing;

#[path = "../api_gaps_89.rs"]
mod api_gaps_89;

#[path = "../api_surface_audit.rs"]
mod api_surface_audit;

#[path = "../archaeology_completion_history.rs"]
mod archaeology_completion_history;

#[path = "../aura_application_display_count.rs"]
mod aura_application_display_count;

#[path = "../aura_spell_classification_identifiers.rs"]
mod aura_spell_classification_identifiers;

#[path = "../batch3_wrath_attack.rs"]
mod batch3_wrath_attack;

#[path = "../battle_net_legacy_friends.rs"]
mod battle_net_legacy_friends;

#[path = "../battlefield_lfg_probes.rs"]
mod battlefield_lfg_probes;

#[path = "../blizzard_auction_house_item_key_roundtrip.rs"]
mod blizzard_auction_house_item_key_roundtrip;

#[path = "../blizzard_auction_house_search_context.rs"]
mod blizzard_auction_house_search_context;

#[path = "../blizzard_auth_challenge_ui_globals.rs"]
mod blizzard_auth_challenge_ui_globals;

#[path = "../blizzard_auth_challenge_ui_submit.rs"]
mod blizzard_auth_challenge_ui_submit;

#[path = "../blizzard_auth_challenge_ui_templates.rs"]
mod blizzard_auth_challenge_ui_templates;

#[path = "../blizzard_auto_complete_escape.rs"]
mod blizzard_auto_complete_escape;

#[path = "../blizzard_auto_complete_popup_list_highlight.rs"]
mod blizzard_auto_complete_popup_list_highlight;

#[path = "../blizzard_auto_complete_popup_list_independence.rs"]
mod blizzard_auto_complete_popup_list_independence;

#[path = "../blizzard_auto_complete_popup_list_select.rs"]
mod blizzard_auto_complete_popup_list_select;

#[path = "../blizzard_auto_complete_popup_list_set_callbacks.rs"]
mod blizzard_auto_complete_popup_list_set_callbacks;

#[path = "../blizzard_auto_complete_set_source.rs"]
mod blizzard_auto_complete_set_source;

#[path = "../blizzard_auto_complete_update_results.rs"]
mod blizzard_auto_complete_update_results;

#[path = "../blizzard_azerite_essence_ui_events_registered.rs"]
mod blizzard_azerite_essence_ui_events_registered;

#[path = "../blizzard_azerite_essence_ui_frame_strata.rs"]
mod blizzard_azerite_essence_ui_frame_strata;

#[path = "../blizzard_azerite_essence_ui_milestone_locations.rs"]
mod blizzard_azerite_essence_ui_milestone_locations;

#[path = "../blizzard_azerite_essence_ui_refresh_power_level.rs"]
mod blizzard_azerite_essence_ui_refresh_power_level;

#[path = "../blizzard_azerite_essence_ui_unlock_milestone.rs"]
mod blizzard_azerite_essence_ui_unlock_milestone;

#[path = "../blizzard_azerite_respec_ui_confirm_clears_selection.rs"]
mod blizzard_azerite_respec_ui_confirm_clears_selection;

#[path = "../blizzard_character_create_loads.rs"]
mod blizzard_character_create_loads;

#[path = "../blizzard_chat_frame_util_loads.rs"]
mod blizzard_chat_frame_util_loads;

#[path = "../blizzard_combat_log_base_loads.rs"]
mod blizzard_combat_log_base_loads;

#[path = "../blizzard_covenant_sanctum_loads.rs"]
mod blizzard_covenant_sanctum_loads;

#[path = "../blizzard_damage_meter_loads.rs"]
mod blizzard_damage_meter_loads;

#[path = "../blizzard_declension_frame_loads.rs"]
mod blizzard_declension_frame_loads;

#[path = "../blizzard_delves_difficulty_picker_loads.rs"]
mod blizzard_delves_difficulty_picker_loads;

#[path = "../blizzard_deprecated_spell_book_loads.rs"]
mod blizzard_deprecated_spell_book_loads;

#[path = "../blizzard_garrison_templates_loads.rs"]
mod blizzard_garrison_templates_loads;

#[path = "../blizzard_glue_menu_frame_loads.rs"]
mod blizzard_glue_menu_frame_loads;

#[path = "../blizzard_guild_control_ui_loads.rs"]
mod blizzard_guild_control_ui_loads;

#[path = "../blizzard_housing_controls_loads.rs"]
mod blizzard_housing_controls_loads;

#[path = "../blizzard_housing_cornerstone_loads.rs"]
mod blizzard_housing_cornerstone_loads;

#[path = "../blizzard_housing_house_finder_loads.rs"]
mod blizzard_housing_house_finder_loads;

#[path = "../blizzard_housing_market_cart_loads.rs"]
mod blizzard_housing_market_cart_loads;

#[path = "../blizzard_item_interaction_ui_loads.rs"]
mod blizzard_item_interaction_ui_loads;

#[path = "../blizzard_map_canvas_secure_util_loads.rs"]
mod blizzard_map_canvas_secure_util_loads;

#[path = "../blizzard_objective_tracker_loads.rs"]
mod blizzard_objective_tracker_loads;

#[path = "../blizzard_photo_sharing_loads.rs"]
mod blizzard_photo_sharing_loads;

#[path = "../blizzard_quest_timer_loads.rs"]
mod blizzard_quest_timer_loads;

#[path = "../blizzard_saved_sets_loads.rs"]
mod blizzard_saved_sets_loads;

#[path = "../blizzard_scrapping_machine_ui_loads.rs"]
mod blizzard_scrapping_machine_ui_loads;

#[path = "../blizzard_script_errors_frame_loads.rs"]
mod blizzard_script_errors_frame_loads;

#[path = "../blizzard_secure_transfer_ui_loads.rs"]
mod blizzard_secure_transfer_ui_loads;

#[path = "../blizzard_selector_ui_loads.rs"]
mod blizzard_selector_ui_loads;

#[path = "../blizzard_settings_shared_loads.rs"]
mod blizzard_settings_shared_loads;

#[path = "../blizzard_text_status_bar_loads.rs"]
mod blizzard_text_status_bar_loads;

#[path = "../blizzard_timerunning_util_loads.rs"]
mod blizzard_timerunning_util_loads;

#[path = "../blizzard_trainer_ui_loads.rs"]
mod blizzard_trainer_ui_loads;

#[path = "../blizzard_ui_blizzard_accessibilitytemplates.rs"]
mod blizzard_ui_blizzard_accessibilitytemplates;

#[path = "../blizzard_ui_blizzard_accountstore.rs"]
mod blizzard_ui_blizzard_accountstore;

#[path = "../blizzard_ui_blizzard_actionbarcontroller.rs"]
mod blizzard_ui_blizzard_actionbarcontroller;

#[path = "../blizzard_ui_blizzard_actionstatus.rs"]
mod blizzard_ui_blizzard_actionstatus;

#[path = "../blizzard_ui_blizzard_archaeology_ui.rs"]
mod blizzard_ui_blizzard_archaeology_ui;

#[path = "../blizzard_unit_frame_loads.rs"]
mod blizzard_unit_frame_loads;

#[path = "../blizzard_world_map_loads.rs"]
mod blizzard_world_map_loads;

#[path = "../c_action_highlight_globals.rs"]
mod c_action_highlight_globals;

#[path = "../c_battle_net_probes.rs"]
mod c_battle_net_probes;

#[path = "../c_chat_info_probes.rs"]
mod c_chat_info_probes;

#[path = "../c_collections_filter_defaults_probes.rs"]
mod c_collections_filter_defaults_probes;

#[path = "../c_cooldown_viewer_group_buff_filter.rs"]
mod c_cooldown_viewer_group_buff_filter;

#[path = "../c_encounter_journal_difficulty.rs"]
mod c_encounter_journal_difficulty;

#[path = "../c_namespace_nil_contract.rs"]
mod c_namespace_nil_contract;

#[path = "../c_namespace_noop_replacements.rs"]
mod c_namespace_noop_replacements;

#[path = "../c_pet_battles_probes.rs"]
mod c_pet_battles_probes;

#[path = "../c_reputation_paragon.rs"]
mod c_reputation_paragon;

#[path = "../c_scripted_animations_probes.rs"]
mod c_scripted_animations_probes;

#[path = "../c_spell_flyout_probes.rs"]
mod c_spell_flyout_probes;

#[path = "../c_super_track_probes.rs"]
mod c_super_track_probes;

#[path = "../c_vehicle_possession_globals.rs"]
mod c_vehicle_possession_globals;

#[path = "../calendar_event_index_info.rs"]
mod calendar_event_index_info;

#[path = "../campaign_state_consumer.rs"]
mod campaign_state_consumer;

#[path = "../catalog_shop_product_structures.rs"]
mod catalog_shop_product_structures;

#[path = "../cf2_club_invites.rs"]
mod cf2_club_invites;

#[path = "../cf2_forever.rs"]
mod cf2_forever;

#[path = "../character_create_visual_state.rs"]
mod character_create_visual_state;

#[path = "../chat_enter_binding.rs"]
mod chat_enter_binding;

#[path = "../chat_lockdown_ready_checks.rs"]
mod chat_lockdown_ready_checks;

#[path = "../checkbox.rs"]
mod checkbox;

#[path = "../cinematic_summary.rs"]
mod cinematic_summary;

#[path = "../class_icon_atlas_render.rs"]
mod class_icon_atlas_render;

#[path = "../class_outfits.rs"]
mod class_outfits;

#[path = "../classic_chat_button_frame.rs"]
mod classic_chat_button_frame;

#[path = "../classic_combat_text_wrath.rs"]
mod classic_combat_text_wrath;

#[path = "../classic_consumer_applicability.rs"]
mod classic_consumer_applicability;

#[path = "../classic_flight_master.rs"]
mod classic_flight_master;

#[path = "../classic_item_quality_color.rs"]
mod classic_item_quality_color;

#[path = "../classic_pet_aura_commands.rs"]
mod classic_pet_aura_commands;

#[path = "../classic_quest_green_range.rs"]
mod classic_quest_green_range;

#[path = "../cmd_option_vehicle_ui.rs"]
mod cmd_option_vehicle_ui;

#[path = "../coin_texts.rs"]
mod coin_texts;

#[path = "../combat_log_retire_workarounds_93.rs"]
mod combat_log_retire_workarounds_93;

#[path = "../cooldown_native.rs"]
mod cooldown_native;

#[path = "../cooldown_viewer_availability.rs"]
mod cooldown_viewer_availability;

#[path = "../createframe_defaults.rs"]
mod createframe_defaults;

#[path = "../current_item_query.rs"]
mod current_item_query;

#[path = "../cursor_pickup_lock.rs"]
mod cursor_pickup_lock;

#[path = "../delves_ui.rs"]
mod delves_ui;

#[path = "../display_scale.rs"]
mod display_scale;

#[path = "../dropdown_bootstrap_boundaries.rs"]
mod dropdown_bootstrap_boundaries;

#[path = "../dump_tree.rs"]
mod dump_tree;

#[path = "../duration_text_binding_copy.rs"]
mod duration_text_binding_copy;

#[path = "../edit_mode_cache_startup.rs"]
mod edit_mode_cache_startup;

#[path = "../edit_mode_restart.rs"]
mod edit_mode_restart;

#[path = "../editbox_hide_focus.rs"]
mod editbox_hide_focus;

#[path = "../editbox_highlight_endpoints.rs"]
mod editbox_highlight_endpoints;

#[path = "../encounter_journal_creature_icons.rs"]
mod encounter_journal_creature_icons;

#[path = "../era_world_map.rs"]
mod era_world_map;

#[cfg(feature = "optional-tests")]
#[path = "../event_dispatch_perf.rs"]
mod event_dispatch_perf;

#[path = "../faction_probes.rs"]
mod faction_probes;

#[path = "../fontstring_anchor_pinned_width.rs"]
mod fontstring_anchor_pinned_width;

#[path = "../fontstring_max_lines.rs"]
mod fontstring_max_lines;

#[path = "../forbidden_frames.rs"]
mod forbidden_frames;

#[path = "../forever_auto_roll.rs"]
mod forever_auto_roll;

#[path = "../forever_class_talent_commit.rs"]
mod forever_class_talent_commit;

#[path = "../forever_forbidden_consumers.rs"]
mod forever_forbidden_consumers;

#[path = "../forever_inspect_guild_and_honor.rs"]
mod forever_inspect_guild_and_honor;

#[path = "../forever_items_66.rs"]
mod forever_items_66;

#[path = "../forever_namespace_consumers.rs"]
mod forever_namespace_consumers;

#[path = "../forever_war_mode.rs"]
mod forever_war_mode;

#[path = "../forever_war_mode_desired.rs"]
mod forever_war_mode_desired;

#[path = "../frame_field_taint.rs"]
mod frame_field_taint;

#[path = "../game_time_calendar_invites.rs"]
mod game_time_calendar_invites;

#[path = "../gamepad_stick.rs"]
mod gamepad_stick;

#[path = "../glue_enter_world.rs"]
mod glue_enter_world;

#[path = "../glue_login.rs"]
mod glue_login;

#[path = "../glue_login_background.rs"]
mod glue_login_background;

#[path = "../gossip_option_requests.rs"]
mod gossip_option_requests;

#[path = "../hero_talents_selection_nodes.rs"]
mod hero_talents_selection_nodes;

#[path = "../hook_script.rs"]
mod hook_script;

#[path = "../intl_currency_metadata.rs"]
mod intl_currency_metadata;

#[path = "../inventory_purchase_consumers.rs"]
mod inventory_purchase_consumers;

#[path = "../issue13_spell_range.rs"]
mod issue13_spell_range;

#[path = "../item_creation_context_api.rs"]
mod item_creation_context_api;

#[path = "../item_dressability.rs"]
mod item_dressability;

#[path = "../item_equipped_consumer.rs"]
mod item_equipped_consumer;

#[path = "../item_equipped_query.rs"]
mod item_equipped_query;

#[path = "../item_equipped_type_api.rs"]
mod item_equipped_type_api;

#[path = "../item_gem_api.rs"]
mod item_gem_api;

#[path = "../item_owned_identity.rs"]
mod item_owned_identity;

#[path = "../item_range_classifier.rs"]
mod item_range_classifier;

#[path = "../item_usability_api.rs"]
mod item_usability_api;

#[path = "../keep_models_89.rs"]
mod keep_models_89;

#[path = "../legacy_macro_spell_globals.rs"]
mod legacy_macro_spell_globals;

#[path = "../lfd_globals.rs"]
mod lfd_globals;

#[path = "../lfg_follower_instance.rs"]
mod lfg_follower_instance;

#[path = "../lfg_legacy_defaults_retirement.rs"]
mod lfg_legacy_defaults_retirement;

#[path = "../lfg_listing_requirements.rs"]
mod lfg_listing_requirements;

#[path = "../load_order.rs"]
mod load_order;

#[path = "../locale_info.rs"]
mod locale_info;

#[path = "../loot_specialization.rs"]
mod loot_specialization;

#[path = "../lua_vararg_regression.rs"]
mod lua_vararg_regression;

#[path = "../luaobjects_profile_gates.rs"]
mod luaobjects_profile_gates;

#[path = "../merchant_buyback_reads.rs"]
mod merchant_buyback_reads;

#[path = "../meta_key_sides.rs"]
mod meta_key_sides;

#[path = "../methods_button.rs"]
mod methods_button;

#[path = "../methods_hierarchy.rs"]
mod methods_hierarchy;

#[path = "../minimap_icon_scale.rs"]
mod minimap_icon_scale;

#[path = "../mists_achievements_calendar_panel.rs"]
mod mists_achievements_calendar_panel;

#[path = "../mists_action_bars_panel.rs"]
mod mists_action_bars_panel;

#[path = "../mists_addonlist_interactions.rs"]
mod mists_addonlist_interactions;

#[path = "../mists_big_defensive.rs"]
mod mists_big_defensive;

#[path = "../mists_character_reputation_panels.rs"]
mod mists_character_reputation_panels;

#[path = "../mists_currency_amounts.rs"]
mod mists_currency_amounts;

#[path = "../mists_interactive_legacy_apis.rs"]
mod mists_interactive_legacy_apis;

#[path = "../mists_script_error_logging.rs"]
mod mists_script_error_logging;

#[cfg(feature = "optional-tests")]
#[path = "../mists_store_cursor.rs"]
mod mists_store_cursor;

#[path = "../model_set_unit_identity_followups.rs"]
mod model_set_unit_identity_followups;

#[path = "../movement_verbs.rs"]
mod movement_verbs;

#[cfg(feature = "optional-tests")]
#[path = "../objective_tracker_original_animation.rs"]
mod objective_tracker_original_animation;

#[path = "../override_bindings.rs"]
mod override_bindings;

#[path = "../p1200_rest_action_weekly.rs"]
mod p1200_rest_action_weekly;

#[path = "../p1200_rest_item_binding.rs"]
mod p1200_rest_item_binding;

#[path = "../p1200_rest_outfit_tooltip.rs"]
mod p1200_rest_outfit_tooltip;

#[path = "../p1200_rest_policy.rs"]
mod p1200_rest_policy;

#[path = "../panel_runtime_methods.rs"]
mod panel_runtime_methods;

#[path = "../party_min_level_forever.rs"]
mod party_min_level_forever;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_7_publication_sweep.rs"]
mod patch_10_0_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_0_cached_surfaces.rs"]
mod patch_10_1_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_0_publication_fixes.rs"]
mod patch_10_1_0_publication_fixes;

#[path = "../patch_10_1_7_cached_surfaces.rs"]
mod patch_10_1_7_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_0_publication_sweep.rs"]
mod patch_10_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_5_probe_factory.rs"]
mod patch_10_2_5_probe_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_2_publication_fixes.rs"]
mod patch_11_0_2_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_5_publication_fixes.rs"]
mod patch_11_0_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_crafting_shapes.rs"]
mod patch_12_0_0_crafting_shapes;

#[path = "../patch_12_0_0_enums.rs"]
mod patch_12_0_0_enums;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_publication_sweep.rs"]
mod patch_12_0_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_navigation_aura_entry.rs"]
mod patch_12_0_5_navigation_aura_entry;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_cvars.rs"]
mod patch_12_0_7_cvars;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_widget_secret_aspects.rs"]
mod patch_12_0_7_widget_secret_aspects;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_managed_aura_tooltips.rs"]
mod patch_12_1_0_managed_aura_tooltips;

#[path = "../patch_12_1_0_publication_sweep.rs"]
mod patch_12_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_0_1_publication_sweep.rs"]
mod patch_5_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_1_0_publication_sweep.rs"]
mod patch_5_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_0_2_behavior.rs"]
mod patch_6_0_2_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_2_0_behavior.rs"]
mod patch_6_2_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_2_4_publication_sweep.rs"]
mod patch_6_2_4_publication_sweep;

#[path = "../patch_7_3_0_cached_behavior.rs"]
mod patch_7_3_0_cached_behavior;

#[path = "../patch_8_2_0_classic_surfaces.rs"]
mod patch_8_2_0_classic_surfaces;

#[path = "../patch_9_0_1_publication_sweep.rs"]
mod patch_9_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_5_publication_sweep.rs"]
mod patch_9_1_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_0_retirements.rs"]
mod patch_9_2_0_retirements;

#[path = "../pending_invite_confirmation.rs"]
mod pending_invite_confirmation;

#[cfg(feature = "gui")]
#[path = "../perf/event_dispatch.rs"]
pub(crate) mod perf_event_dispatch;

#[path = "../personal_resource_game_rule.rs"]
mod personal_resource_game_rule;

#[path = "../pet_stats.rs"]
mod pet_stats;

#[path = "../player_facing.rs"]
mod player_facing;

#[path = "../player_languages.rs"]
mod player_languages;

#[path = "../pool_api.rs"]
mod pool_api;

#[path = "../private_aura_sound_add_context.rs"]
mod private_aura_sound_add_context;

#[path = "../protected_frame_enforcement.rs"]
mod protected_frame_enforcement;

#[path = "../protected_movement_reporter.rs"]
mod protected_movement_reporter;

#[path = "../ptr_data_derived.rs"]
mod ptr_data_derived;

#[path = "../ptr_input_interface_style.rs"]
mod ptr_input_interface_style;

#[path = "../ptr_loss_of_control_consumer.rs"]
mod ptr_loss_of_control_consumer;

#[path = "../ptr_module_import.rs"]
mod ptr_module_import;

#[path = "../ptr_quest_reward_factions.rs"]
mod ptr_quest_reward_factions;

#[path = "../ptr_tooltip_hover_leave.rs"]
mod ptr_tooltip_hover_leave;

#[path = "../ptr_world_bindings.rs"]
mod ptr_world_bindings;

#[path = "../ptr_worldmap_queries.rs"]
mod ptr_worldmap_queries;

#[path = "../publication_deprecated_alias.rs"]
mod publication_deprecated_alias;

#[path = "../pvp_subzone_poi.rs"]
mod pvp_subzone_poi;

#[path = "../quest_details.rs"]
mod quest_details;

#[path = "../quest_frame_show_quest_portrait.rs"]
mod quest_frame_show_quest_portrait;

#[path = "../quest_readiness.rs"]
mod quest_readiness;

#[path = "../recipe_requirements.rs"]
mod recipe_requirements;

#[path = "../recruit_a_friend_cooldown.rs"]
mod recruit_a_friend_cooldown;

#[path = "../report_system.rs"]
mod report_system;

#[path = "../restriction_reporting.rs"]
mod restriction_reporting;

#[path = "../retail_namespace_consumers.rs"]
mod retail_namespace_consumers;

#[path = "../retail_ui_fix58.rs"]
mod retail_ui_fix58;

#[path = "../retail_visible_ui_16.rs"]
mod retail_visible_ui_16;

#[path = "../run_tests_party.rs"]
mod run_tests_party;

#[path = "../runtime_persistence_paths.rs"]
mod runtime_persistence_paths;

#[path = "../saved_instance_window.rs"]
mod saved_instance_window;

#[path = "../scroll_widgets_minimal.rs"]
mod scroll_widgets_minimal;

#[path = "../seconds_formatter_native.rs"]
mod seconds_formatter_native;

#[path = "../secret_display_inputs.rs"]
mod secret_display_inputs;

#[path = "../secret_returns.rs"]
mod secret_returns;

#[path = "../secretwrap_taint_r12.rs"]
mod secretwrap_taint_r12;

#[path = "../secure_handler_api.rs"]
mod secure_handler_api;

#[path = "../secureenv_isolation.rs"]
mod secureenv_isolation;

#[path = "../server_snapshot_capture_bags.rs"]
mod server_snapshot_capture_bags;

#[path = "../simple_html.rs"]
mod simple_html;

#[path = "../slider_step_assignment.rs"]
mod slider_step_assignment;

#[path = "../spectating_calls.rs"]
mod spectating_calls;

#[path = "../spell_bonus_stat_security.rs"]
mod spell_bonus_stat_security;

#[path = "../spell_confirmation_prompts.rs"]
mod spell_confirmation_prompts;

#[path = "../ss_p1_ptr_preservation.rs"]
mod ss_p1_ptr_preservation;

#[path = "../startup_namespace_models.rs"]
mod startup_namespace_models;

#[path = "../status_tracking_bar_selection_hidden.rs"]
mod status_tracking_bar_selection_hidden;

#[path = "../stub_e_chat_followup.rs"]
mod stub_e_chat_followup;

#[path = "../stub_l_adventureguide_ownership.rs"]
mod stub_l_adventureguide_ownership;

#[path = "../stub_o_chat_owner.rs"]
mod stub_o_chat_owner;

#[path = "../stub_o_panel_core.rs"]
mod stub_o_panel_core;

#[path = "../stub_o_panel_next.rs"]
mod stub_o_panel_next;

#[cfg(feature = "optional-tests")]
#[path = "../talent_panel_onupdate_perf.rs"]
mod talent_panel_onupdate_perf;

#[path = "../talent_spec_probes.rs"]
mod talent_spec_probes;

#[path = "../test_shards.rs"]
mod test_shards;

#[path = "../test_showuipanel.rs"]
mod test_showuipanel;

#[path = "../test_showuipanel_reputation.rs"]
mod test_showuipanel_reputation;

#[path = "../text_shadow_render.rs"]
mod text_shadow_render;

#[path = "../timer_callback_container.rs"]
mod timer_callback_container;

#[path = "../timer_callback_provenance.rs"]
mod timer_callback_provenance;

#[path = "../tooltip_anchoring.rs"]
mod tooltip_anchoring;

#[path = "../tooltip_artifact_item.rs"]
mod tooltip_artifact_item;

#[path = "../tooltip_attachments_lane.rs"]
mod tooltip_attachments_lane;

#[path = "../tooltip_bag_repair_cost.rs"]
mod tooltip_bag_repair_cost;

#[path = "../tooltip_comparison_api.rs"]
mod tooltip_comparison_api;

#[path = "../tooltip_conduit.rs"]
mod tooltip_conduit;

#[path = "../tooltip_data_buyback_consumer.rs"]
mod tooltip_data_buyback_consumer;

#[path = "../tooltip_equipment_set.rs"]
mod tooltip_equipment_set;

#[path = "../tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

#[path = "../tooltip_hover_helpers.rs"]
mod tooltip_hover_helpers;

#[path = "../tooltip_inventory_item_by_id.rs"]
mod tooltip_inventory_item_by_id;

#[path = "../tooltip_loot_item_index.rs"]
mod tooltip_loot_item_index;

#[cfg(feature = "optional-tests")]
#[path = "../tooltip_minimum_width.rs"]
mod tooltip_minimum_width;

#[path = "../tooltip_owner_clear_consumer.rs"]
mod tooltip_owner_clear_consumer;

#[path = "../tooltip_processor_retirement.rs"]
mod tooltip_processor_retirement;

#[path = "../tooltip_pvp_talent.rs"]
mod tooltip_pvp_talent;

#[path = "../tooltip_script_names.rs"]
mod tooltip_script_names;

#[path = "../tooltip_socket.rs"]
mod tooltip_socket;

#[path = "../tooltip_texture_rows.rs"]
mod tooltip_texture_rows;

#[path = "../tooltip_texture_secrecy.rs"]
mod tooltip_texture_secrecy;

#[path = "../tooltip_totem_getter.rs"]
mod tooltip_totem_getter;

#[path = "../tooltip_unit_debuff_security.rs"]
mod tooltip_unit_debuff_security;

#[path = "../tooltip_verified_lane.rs"]
mod tooltip_verified_lane;

#[path = "../tooltip_word_wrap_min_width.rs"]
mod tooltip_word_wrap_min_width;

#[path = "../trade_skill_catalog_projections.rs"]
mod trade_skill_catalog_projections;

#[path = "../trade_skill_recipe_filters.rs"]
mod trade_skill_recipe_filters;

#[path = "../ui_fix_73.rs"]
mod ui_fix_73;

#[path = "../ui_widget_container_boundary.rs"]
mod ui_widget_container_boundary;

#[path = "../ui_widget_horizontal_currencies.rs"]
mod ui_widget_horizontal_currencies;

#[path = "../ui_widget_horizontal_currencies_selector.rs"]
mod ui_widget_horizontal_currencies_selector;

#[path = "../ui_widget_manager_hud_containers.rs"]
mod ui_widget_manager_hud_containers;

#[path = "../ui_widget_manager_hud_selections.rs"]
mod ui_widget_manager_hud_selections;

#[path = "../ui_widget_manager_security.rs"]
mod ui_widget_manager_security;

#[path = "../ui_widget_manager_text_state.rs"]
mod ui_widget_manager_text_state;

#[path = "../ui_widget_map_pin_animation.rs"]
mod ui_widget_map_pin_animation;

#[path = "../ui_widget_spacer_selector_red.rs"]
mod ui_widget_spacer_selector_red;

#[path = "../ui_widget_text_with_subtext.rs"]
mod ui_widget_text_with_subtext;

#[path = "../unit_attack_speed.rs"]
mod unit_attack_speed;

#[path = "../unit_aura_event_payload.rs"]
mod unit_aura_event_payload;

#[path = "../unit_aura_slot_enumeration_arguments.rs"]
mod unit_aura_slot_enumeration_arguments;

#[path = "../unit_empowered_stage_percentages.rs"]
mod unit_empowered_stage_percentages;

#[path = "../unit_event_second_unit.rs"]
mod unit_event_second_unit;

#[path = "../unit_family_resistance_difficulty.rs"]
mod unit_family_resistance_difficulty;

#[path = "../unit_in_subgroup.rs"]
mod unit_in_subgroup;

#[path = "../unit_spell_target_name.rs"]
mod unit_spell_target_name;

#[path = "../utility_api.rs"]
mod utility_api;

#[path = "../visible_ui_17_guild_rename.rs"]
mod visible_ui_17_guild_rename;

#[path = "../visible_ui_mastery_zone.rs"]
mod visible_ui_mastery_zone;

#[path = "../voice_connection_consumer.rs"]
mod voice_connection_consumer;

#[path = "../wowforever_social_enums.rs"]
mod wowforever_social_enums;

#[path = "../wowless_debug_math.rs"]
mod wowless_debug_math;

#[path = "../wowless_generated_events.rs"]
mod wowless_generated_events;

#[path = "../wowless_generated_impltests.rs"]
mod wowless_generated_impltests;

#[path = "../wowless_globals.rs"]
mod wowless_globals;

#[path = "../wowless_uiobjects.rs"]
mod wowless_uiobjects;

#[path = "../wowless_xml_wrapper.rs"]
mod wowless_xml_wrapper;

#[path = "../wrath_auction_fixture.rs"]
mod wrath_auction_fixture;

#[path = "../wrath_friends_legacy.rs"]
mod wrath_friends_legacy;

#[path = "../wrath_knowledge_base.rs"]
mod wrath_knowledge_base;

#[path = "../wrath_macro_panel.rs"]
mod wrath_macro_panel;

#[path = "../wrath_quest_log_projection.rs"]
mod wrath_quest_log_projection;

#[path = "../wrath_residual_b.rs"]
mod wrath_residual_b;

#[path = "../wrath_world_map_areas.rs"]
mod wrath_world_map_areas;

#[path = "../xml_create_error_reporting.rs"]
mod xml_create_error_reporting;

#[path = "../xml_frame_strata.rs"]
mod xml_frame_strata;

#[path = "../xml_handler_tags.rs"]
mod xml_handler_tags;

#[path = "../xml_intrinsic_tags.rs"]
mod xml_intrinsic_tags;

#[path = "../xml_parsing_animations.rs"]
mod xml_parsing_animations;
