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

#[path = "../achievement_eligible_watch_frame.rs"]
mod achievement_eligible_watch_frame;

#[path = "../achievement_search_bootstrap_boundaries.rs"]
mod achievement_search_bootstrap_boundaries;

#[path = "../action_slot_argument.rs"]
mod action_slot_argument;

#[path = "../action_spell_slot_identifiers.rs"]
mod action_spell_slot_identifiers;

#[path = "../addon_coverage_lod.rs"]
mod addon_coverage_lod;

#[path = "../addon_messages.rs"]
mod addon_messages;

#[path = "../addon_runtime_dependencies.rs"]
mod addon_runtime_dependencies;

#[path = "../admin_economy_api.rs"]
mod admin_economy_api;

#[path = "../allied_race_window.rs"]
mod allied_race_window;

#[cfg(feature = "optional-tests")]
#[path = "../anchor_perf.rs"]
mod anchor_perf;

#[path = "../anim_target_visibility.rs"]
mod anim_target_visibility;

#[path = "../animation_factory.rs"]
mod animation_factory;

#[path = "../animation_factory_templates.rs"]
mod animation_factory_templates;

#[path = "../api_gaps_40_consumers.rs"]
mod api_gaps_40_consumers;

#[path = "../api_gaps_78_consumers.rs"]
mod api_gaps_78_consumers;

#[path = "../api_gaps_80_consumers.rs"]
mod api_gaps_80_consumers;

#[path = "../api_gaps_86.rs"]
mod api_gaps_86;

#[path = "../api_shape_item_upgrade.rs"]
mod api_shape_item_upgrade;

#[path = "../area_poi_patch_12_0_5.rs"]
mod area_poi_patch_12_0_5;

#[path = "../aura_container_missing_queries.rs"]
mod aura_container_missing_queries;

#[path = "../aura_spell_identifier.rs"]
mod aura_spell_identifier;

#[path = "../auto_equip_cursor.rs"]
mod auto_equip_cursor;

#[path = "../autoroll_compat.rs"]
mod autoroll_compat;

#[path = "../batch3_wrath_include.rs"]
mod batch3_wrath_include;

#[path = "../batch3_wrath_templates.rs"]
mod batch3_wrath_templates;

#[path = "../blizzard_auction_house_saved_vars.rs"]
mod blizzard_auction_house_saved_vars;

#[path = "../blizzard_auction_house_show_hide.rs"]
mod blizzard_auction_house_show_hide;

#[path = "../blizzard_auto_complete_color_keys.rs"]
mod blizzard_auto_complete_color_keys;

#[path = "../blizzard_auto_complete_exact_match_filter.rs"]
mod blizzard_auto_complete_exact_match_filter;

#[path = "../blizzard_auto_complete_keys.rs"]
mod blizzard_auto_complete_keys;

#[path = "../blizzard_auto_complete_popup_list_display_callback.rs"]
mod blizzard_auto_complete_popup_list_display_callback;

#[path = "../blizzard_auto_complete_popup_list_max_entries.rs"]
mod blizzard_auto_complete_popup_list_max_entries;

#[path = "../blizzard_auto_complete_popup_list_row_show.rs"]
mod blizzard_auto_complete_popup_list_row_show;

#[path = "../blizzard_auto_complete_popup_list_set_results.rs"]
mod blizzard_auto_complete_popup_list_set_results;

#[path = "../blizzard_auto_complete_popup_list_update_no_callback.rs"]
mod blizzard_auto_complete_popup_list_update_no_callback;

#[path = "../blizzard_azerite_essence_ui_milestone_radial_layout.rs"]
mod blizzard_azerite_essence_ui_milestone_radial_layout;

#[path = "../blizzard_azerite_essence_ui_modelscene_sub_scene_ids.rs"]
mod blizzard_azerite_essence_ui_modelscene_sub_scene_ids;

#[path = "../blizzard_azerite_essence_ui_reveal_anim.rs"]
mod blizzard_azerite_essence_ui_reveal_anim;

#[path = "../blizzard_azerite_essence_ui_templates_registered.rs"]
mod blizzard_azerite_essence_ui_templates_registered;

#[path = "../blizzard_azerite_respec_ui_frame_template.rs"]
mod blizzard_azerite_respec_ui_frame_template;

#[path = "../blizzard_azerite_respec_ui_loads.rs"]
mod blizzard_azerite_respec_ui_loads;

#[path = "../blizzard_azerite_respec_ui_mixins_exposed.rs"]
mod blizzard_azerite_respec_ui_mixins_exposed;

#[path = "../blizzard_azerite_respec_ui_on_hide_clears_interaction.rs"]
mod blizzard_azerite_respec_ui_on_hide_clears_interaction;

#[path = "../blizzard_azerite_respec_ui_set_respec_item_slot_clear.rs"]
mod blizzard_azerite_respec_ui_set_respec_item_slot_clear;

#[path = "../blizzard_behavioral_messaging_loads.rs"]
mod blizzard_behavioral_messaging_loads;

#[path = "../blizzard_black_market_ui_loads.rs"]
mod blizzard_black_market_ui_loads;

#[path = "../blizzard_catalog_shop_refund_flow_loads.rs"]
mod blizzard_catalog_shop_refund_flow_loads;

#[path = "../blizzard_challenges_ui_loads.rs"]
mod blizzard_challenges_ui_loads;

#[path = "../blizzard_channels_loads.rs"]
mod blizzard_channels_loads;

#[path = "../blizzard_character_customize_loads.rs"]
mod blizzard_character_customize_loads;

#[path = "../blizzard_class_trial_secure_loads.rs"]
mod blizzard_class_trial_secure_loads;

#[path = "../blizzard_click_binding_ui_loads.rs"]
mod blizzard_click_binding_ui_loads;

#[path = "../blizzard_combat_log_processor_loads.rs"]
mod blizzard_combat_log_processor_loads;

#[path = "../blizzard_communities_loads.rs"]
mod blizzard_communities_loads;

#[path = "../blizzard_content_tracking_loads.rs"]
mod blizzard_content_tracking_loads;

#[path = "../blizzard_contribution_loads.rs"]
mod blizzard_contribution_loads;

#[path = "../blizzard_cooldown_viewer_loads.rs"]
mod blizzard_cooldown_viewer_loads;

#[path = "../blizzard_covenant_preview_ui_loads.rs"]
mod blizzard_covenant_preview_ui_loads;

#[path = "../blizzard_death_recap_loads.rs"]
mod blizzard_death_recap_loads;

#[path = "../blizzard_deprecated_loads.rs"]
mod blizzard_deprecated_loads;

#[path = "../blizzard_encounter_journal_loads.rs"]
mod blizzard_encounter_journal_loads;

#[path = "../blizzard_generic_shopping_cart_loads.rs"]
mod blizzard_generic_shopping_cart_loads;

#[path = "../blizzard_group_finder_loads.rs"]
mod blizzard_group_finder_loads;

#[path = "../blizzard_guild_rename_loads.rs"]
mod blizzard_guild_rename_loads;

#[path = "../blizzard_housing_dashboard_loads.rs"]
mod blizzard_housing_dashboard_loads;

#[path = "../blizzard_hud_inventory_templates_loads.rs"]
mod blizzard_hud_inventory_templates_loads;

#[path = "../blizzard_hybrid_minimap_loads.rs"]
mod blizzard_hybrid_minimap_loads;

#[path = "../blizzard_ime_loads.rs"]
mod blizzard_ime_loads;

#[path = "../blizzard_interaction_lane.rs"]
mod blizzard_interaction_lane;

#[path = "../blizzard_item_button_loads.rs"]
mod blizzard_item_button_loads;

#[path = "../blizzard_map_lane.rs"]
mod blizzard_map_lane;

#[path = "../blizzard_maw_buffs_loads.rs"]
mod blizzard_maw_buffs_loads;

#[path = "../blizzard_money_frame_loads.rs"]
mod blizzard_money_frame_loads;

#[path = "../blizzard_new_player_experience_guide_loads.rs"]
mod blizzard_new_player_experience_guide_loads;

#[path = "../blizzard_override_action_bar_loads.rs"]
mod blizzard_override_action_bar_loads;

#[path = "../blizzard_personal_resource_display_loads.rs"]
mod blizzard_personal_resource_display_loads;

#[path = "../blizzard_ping_ui_loads.rs"]
mod blizzard_ping_ui_loads;

#[path = "../blizzard_recent_allies_loads.rs"]
mod blizzard_recent_allies_loads;

#[path = "../blizzard_shared_widget_frames_loads.rs"]
mod blizzard_shared_widget_frames_loads;

#[path = "../blizzard_shared_xml_game_loads.rs"]
mod blizzard_shared_xml_game_loads;

#[path = "../blizzard_static_popup_game_loads.rs"]
mod blizzard_static_popup_game_loads;

#[path = "../blizzard_static_popup_glue_loads.rs"]
mod blizzard_static_popup_glue_loads;

#[path = "../blizzard_transform_manipulator_loads.rs"]
mod blizzard_transform_manipulator_loads;

#[path = "../blizzard_ui_blizzard_adventuremap.rs"]
mod blizzard_ui_blizzard_adventuremap;

#[path = "../blizzard_ui_blizzard_artifact_ui.rs"]
mod blizzard_ui_blizzard_artifact_ui;

#[path = "../blizzard_ui_panel_templates_loads.rs"]
mod blizzard_ui_panel_templates_loads;

#[path = "../blizzard_ui_panels_game_loads.rs"]
mod blizzard_ui_panels_game_loads;

#[path = "../blizzard_wow_survey_ui_loads.rs"]
mod blizzard_wow_survey_ui_loads;

#[path = "../c_action_bar_slot_mutation.rs"]
mod c_action_bar_slot_mutation;

#[path = "../c_auction_house_bid_purchase.rs"]
mod c_auction_house_bid_purchase;

#[path = "../c_auction_house_browse_query.rs"]
mod c_auction_house_browse_query;

#[path = "../c_campaign_covenant_defaults_probes.rs"]
mod c_campaign_covenant_defaults_probes;

#[path = "../c_character_services_probes.rs"]
mod c_character_services_probes;

#[path = "../c_class_trial.rs"]
mod c_class_trial;

#[path = "../c_crafting_orders_probes.rs"]
mod c_crafting_orders_probes;

#[path = "../c_cursor.rs"]
mod c_cursor;

#[path = "../c_factory_m4_contracts.rs"]
mod c_factory_m4_contracts;

#[path = "../c_map_bounty_set_maps.rs"]
mod c_map_bounty_set_maps;

#[path = "../c_map_probes.rs"]
mod c_map_probes;

#[cfg(feature = "optional-tests")]
#[path = "../c_namespace_diff_coverage.rs"]
mod c_namespace_diff_coverage;

#[path = "../c_pvp_is_active_battlefield.rs"]
mod c_pvp_is_active_battlefield;

#[path = "../c_small_namespaces_probes.rs"]
mod c_small_namespaces_probes;

#[path = "../c_ui_widget_manager_button_header.rs"]
mod c_ui_widget_manager_button_header;

#[path = "../callback_warnings.rs"]
mod callback_warnings;

#[path = "../campaign_info.rs"]
mod campaign_info;

#[path = "../cf2_gamepad_temp_cvars.rs"]
mod cf2_gamepad_temp_cvars;

#[path = "../cf2_group_buff_preservation.rs"]
mod cf2_group_buff_preservation;

#[path = "../cf2_supertracking_restored.rs"]
mod cf2_supertracking_restored;

#[path = "../cf2_tts_shape_contract.rs"]
mod cf2_tts_shape_contract;

#[path = "../cfactory_cf2_social_preservation.rs"]
mod cfactory_cf2_social_preservation;

#[path = "../chat_messaging_lockdown.rs"]
mod chat_messaging_lockdown;

#[path = "../chat_window_verbs.rs"]
mod chat_window_verbs;

#[path = "../class_talents_config.rs"]
mod class_talents_config;

#[path = "../classic_action_cooldown.rs"]
mod classic_action_cooldown;

#[path = "../classic_action_tooltips.rs"]
mod classic_action_tooltips;

#[path = "../classic_bags_bank.rs"]
mod classic_bags_bank;

#[path = "../classic_battle_net.rs"]
mod classic_battle_net;

#[path = "../classic_battlefield_score.rs"]
mod classic_battlefield_score;

#[path = "../classic_cast_times.rs"]
mod classic_cast_times;

#[path = "../classic_chat_mail_pvp.rs"]
mod classic_chat_mail_pvp;

#[path = "../classic_chat_settings.rs"]
mod classic_chat_settings;

#[path = "../classic_class_names.rs"]
mod classic_class_names;

#[path = "../classic_client_services.rs"]
mod classic_client_services;

#[path = "../classic_combatlog_mists_panel.rs"]
mod classic_combatlog_mists_panel;

#[path = "../classic_confirm_bind_on_use.rs"]
mod classic_confirm_bind_on_use;

#[path = "../classic_currency_backpack.rs"]
mod classic_currency_backpack;

#[path = "../classic_dress_up.rs"]
mod classic_dress_up;

#[path = "../classic_friends_who.rs"]
mod classic_friends_who;

#[path = "../classic_gossip_window.rs"]
mod classic_gossip_window;

#[path = "../classic_group_finder_requests.rs"]
mod classic_group_finder_requests;

#[path = "../classic_guild_commands.rs"]
mod classic_guild_commands;

#[path = "../classic_instance_dialogs.rs"]
mod classic_instance_dialogs;

#[path = "../classic_item_tooltips.rs"]
mod classic_item_tooltips;

#[path = "../classic_loot_history.rs"]
mod classic_loot_history;

#[path = "../classic_map_data.rs"]
mod classic_map_data;

#[path = "../classic_merchant.rs"]
mod classic_merchant;

#[path = "../classic_named_bindings.rs"]
mod classic_named_bindings;

#[path = "../classic_party_commands.rs"]
mod classic_party_commands;

#[path = "../classic_pet_spell_book.rs"]
mod classic_pet_spell_book;

#[path = "../classic_pet_stable.rs"]
mod classic_pet_stable;

#[path = "../classic_player_commands.rs"]
mod classic_player_commands;

#[path = "../classic_player_dialogs.rs"]
mod classic_player_dialogs;

#[path = "../classic_quest_buttons.rs"]
mod classic_quest_buttons;

#[path = "../classic_quest_log_rows.rs"]
mod classic_quest_log_rows;

#[path = "../classic_quest_rewards.rs"]
mod classic_quest_rewards;

#[path = "../classic_region_set_all_points.rs"]
mod classic_region_set_all_points;

#[path = "../classic_relic_slot.rs"]
mod classic_relic_slot;

#[path = "../classic_reputation_pane.rs"]
mod classic_reputation_pane;

#[path = "../classic_request_windows.rs"]
mod classic_request_windows;

#[path = "../classic_shared_queries.rs"]
mod classic_shared_queries;

#[path = "../classic_spellbook_sources.rs"]
mod classic_spellbook_sources;

#[path = "../classic_startup_namespaces.rs"]
mod classic_startup_namespaces;

#[path = "../classic_tracking.rs"]
mod classic_tracking;

#[path = "../classic_unit_chat_queries.rs"]
mod classic_unit_chat_queries;

#[path = "../classic_widget_recognition.rs"]
mod classic_widget_recognition;

#[path = "../close_frames.rs"]
mod close_frames;

#[path = "../cmd_option_selected_unit.rs"]
mod cmd_option_selected_unit;

#[path = "../combat_audio_known_targets.rs"]
mod combat_audio_known_targets;

#[path = "../compact_raid_manager_quads.rs"]
mod compact_raid_manager_quads;

#[cfg(feature = "optional-tests")]
#[path = "../constants_diff_coverage.rs"]
mod constants_diff_coverage;

#[path = "../cooldown_aura_spell_identifiers.rs"]
mod cooldown_aura_spell_identifiers;

#[path = "../covenant_renown_toast_selection.rs"]
mod covenant_renown_toast_selection;

#[path = "../crafted_quality_owned.rs"]
mod crafted_quality_owned;

#[path = "../cross_faction_party_consumer.rs"]
mod cross_faction_party_consumer;

#[path = "../currency_link_reagent.rs"]
mod currency_link_reagent;

#[path = "../discord_guild_link_shapes.rs"]
mod discord_guild_link_shapes;

#[path = "../documented_client_functions.rs"]
mod documented_client_functions;

#[path = "../documented_voice_functions.rs"]
mod documented_voice_functions;

#[path = "../dropdown_mixin_bootstrap_boundaries.rs"]
mod dropdown_mixin_bootstrap_boundaries;

#[path = "../editmode_glue_owners.rs"]
mod editmode_glue_owners;

#[path = "../equip_moves_item.rs"]
mod equip_moves_item;

#[path = "../event_scheduler.rs"]
mod event_scheduler;

#[path = "../external_event_url.rs"]
mod external_event_url;

#[path = "../f2_original_mouse_consumers.rs"]
mod f2_original_mouse_consumers;

#[path = "../forever_action_range.rs"]
mod forever_action_range;

#[path = "../forever_audit5_consumers.rs"]
mod forever_audit5_consumers;

#[path = "../forever_brawl_state.rs"]
mod forever_brawl_state;

#[path = "../forever_gamepad_auto_loot.rs"]
mod forever_gamepad_auto_loot;

#[path = "../forever_legacy_tree.rs"]
mod forever_legacy_tree;

#[path = "../forever_lobby_queue_consumer.rs"]
mod forever_lobby_queue_consumer;

#[cfg(feature = "optional-tests")]
#[path = "../forever_log_sink.rs"]
mod forever_log_sink;

#[path = "../forever_ping_spot.rs"]
mod forever_ping_spot;

#[path = "../forever_shipped_scenario.rs"]
mod forever_shipped_scenario;

#[path = "../forever_stamina_health.rs"]
mod forever_stamina_health;

#[path = "../forever_ui65.rs"]
mod forever_ui65;

#[path = "../forever_visible_geometry.rs"]
mod forever_visible_geometry;

#[path = "../forever_visible_ui_13.rs"]
mod forever_visible_ui_13;

#[path = "../forever_visible_ui_16.rs"]
mod forever_visible_ui_16;

#[path = "../forever_visible_ui_57.rs"]
mod forever_visible_ui_57;

#[path = "../frame_creation.rs"]
mod frame_creation;

#[path = "../frame_edit_mode_method_surface.rs"]
mod frame_edit_mode_method_surface;

#[path = "../frame_level.rs"]
mod frame_level;

#[path = "../frame_position_probe.rs"]
mod frame_position_probe;

#[path = "../frame_table_iteration.rs"]
mod frame_table_iteration;

#[path = "../friend_list_edits.rs"]
mod friend_list_edits;

#[path = "../friend_note_mutation.rs"]
mod friend_note_mutation;

#[path = "../full_ui_preload_bootstrap.rs"]
mod full_ui_preload_bootstrap;

#[path = "../game_boot.rs"]
mod game_boot;

#[cfg(feature = "optional-tests")]
#[path = "../game_time_frame_perf.rs"]
mod game_time_frame_perf;

#[path = "../gamepad_mapped_state.rs"]
mod gamepad_mapped_state;

#[path = "../global_event_callbacks.rs"]
mod global_event_callbacks;

#[path = "../globals_legacy.rs"]
mod globals_legacy;

#[path = "../glue_character_select.rs"]
mod glue_character_select;

#[path = "../guild_bank_log_catalog.rs"]
mod guild_bank_log_catalog;

#[path = "../hero_talents.rs"]
mod hero_talents;

#[path = "../housing_catalog_variants.rs"]
mod housing_catalog_variants;

#[path = "../housing_hover_queries.rs"]
mod housing_hover_queries;

#[path = "../housing_neighborhood.rs"]
mod housing_neighborhood;

#[path = "../housing_supplied_policies.rs"]
mod housing_supplied_policies;

#[path = "../i13_action_blocked.rs"]
mod i13_action_blocked;

#[path = "../intl_display_transliteration.rs"]
mod intl_display_transliteration;

#[path = "../inventory_counts.rs"]
mod inventory_counts;

#[path = "../item_info_conversion.rs"]
mod item_info_conversion;

#[path = "../item_targeting.rs"]
mod item_targeting;

#[path = "../item_uniqueness_api.rs"]
mod item_uniqueness_api;

#[path = "../keep_models_86.rs"]
mod keep_models_86;

#[path = "../keep_models_90.rs"]
mod keep_models_90;

#[path = "../legacy_spell_book_verbs.rs"]
mod legacy_spell_book_verbs;

#[path = "../legacy_trigger_tutorial.rs"]
mod legacy_trigger_tutorial;

#[path = "../mail_multiline_scroll_range.rs"]
mod mail_multiline_scroll_range;

#[path = "../major_faction_renown_rewards.rs"]
mod major_faction_renown_rewards;

#[path = "../merchant_repair_capability.rs"]
mod merchant_repair_capability;

#[path = "../method_diff_coverage.rs"]
mod method_diff_coverage;

#[path = "../missing_apis.rs"]
mod missing_apis;

#[path = "../mists_action_micro_bag_status.rs"]
mod mists_action_micro_bag_status;

#[path = "../mists_combat_log_base_loads.rs"]
mod mists_combat_log_base_loads;

#[path = "../mists_compat_bootstrap.rs"]
mod mists_compat_bootstrap;

#[path = "../mists_pet_battle_ui.rs"]
mod mists_pet_battle_ui;

#[path = "../mists_pvp_ui_panel.rs"]
mod mists_pvp_ui_panel;

#[path = "../mists_raid_arena_unit_frames.rs"]
mod mists_raid_arena_unit_frames;

#[path = "../mists_scenario_state.rs"]
mod mists_scenario_state;

#[path = "../mists_start_map.rs"]
mod mists_start_map;

#[path = "../mists_talents_glyphs_panel.rs"]
mod mists_talents_glyphs_panel;

#[path = "../mists_trade_panel.rs"]
mod mists_trade_panel;

#[path = "../mists_transmog_enabled.rs"]
mod mists_transmog_enabled;

#[path = "../mists_world_map_panel.rs"]
mod mists_world_map_panel;

#[path = "../native_defaults_ingame.rs"]
mod native_defaults_ingame;

#[path = "../neighborhood_initiative_forever.rs"]
mod neighborhood_initiative_forever;

#[path = "../objective_tracker_tree.rs"]
mod objective_tracker_tree;

#[path = "../p1210_dye_color_item.rs"]
mod p1210_dye_color_item;

#[path = "../party_convert_to_raid.rs"]
mod party_convert_to_raid;

#[path = "../party_info_instance_abandon.rs"]
mod party_info_instance_abandon;

#[path = "../party_loot_method.rs"]
mod party_loot_method;

#[path = "../party_ping_restrictions.rs"]
mod party_ping_restrictions;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_5_cached_surfaces.rs"]
mod patch_10_1_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_5_publication_fixes.rs"]
mod patch_10_1_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_5_publication_sweep.rs"]
mod patch_10_2_5_publication_sweep;

#[path = "../patch_10_2_6_publication_sweep.rs"]
mod patch_10_2_6_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_7_publication_fixes.rs"]
mod patch_11_1_7_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_2_5_publication_sweep.rs"]
mod patch_11_2_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_cooldown_transitions.rs"]
mod patch_12_0_0_cooldown_transitions;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_lfg_playstyle.rs"]
mod patch_12_0_0_lfg_playstyle;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_0_state_dtos.rs"]
mod patch_12_0_0_state_dtos;

#[path = "../patch_12_0_0_struct_shapes.rs"]
mod patch_12_0_0_struct_shapes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_structure_inputs.rs"]
mod patch_12_0_5_structure_inputs;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_removed_native_surface.rs"]
mod patch_12_0_7_removed_native_surface;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_secret_context.rs"]
mod patch_12_1_0_aura_secret_context;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_resize_to_bounds.rs"]
mod patch_12_1_0_resize_to_bounds;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_rolesets.rs"]
mod patch_12_1_0_rolesets;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_struct_shapes.rs"]
mod patch_12_1_0_struct_shapes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_0_2_factory.rs"]
mod patch_3_0_2_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_3_0_publication_sweep.rs"]
mod patch_3_3_0_publication_sweep;

#[path = "../patch_3_4_2_factory.rs"]
mod patch_3_4_2_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_2_0_publication_sweep.rs"]
mod patch_4_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_0_4_behavior.rs"]
mod patch_5_0_4_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_0_publication_sweep.rs"]
mod patch_5_4_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_0_1_publication_sweep.rs"]
mod patch_6_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_1_0_publication_sweep.rs"]
mod patch_6_1_0_publication_sweep;

#[path = "../patch_7_1_0_behavior.rs"]
mod patch_7_1_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_3_0_publication_sweep.rs"]
mod patch_8_3_0_publication_sweep;

#[cfg(feature = "gui")]
#[path = "../perf/anchor.rs"]
pub(crate) mod perf_anchor;

#[path = "../pet_battle_queue_ptr_consumers.rs"]
mod pet_battle_queue_ptr_consumers;

#[path = "../pet_battles_counts.rs"]
mod pet_battles_counts;

#[path = "../pet_frame.rs"]
mod pet_frame;

#[path = "../pet_spec_infos_absence.rs"]
mod pet_spec_infos_absence;

#[path = "../pet_talent_tree.rs"]
mod pet_talent_tree;

#[path = "../player_actions_consumers.rs"]
mod player_actions_consumers;

#[path = "../player_spells_onload_retire_workarounds_103.rs"]
mod player_spells_onload_retire_workarounds_103;

#[path = "../pr7_channel_icon.rs"]
mod pr7_channel_icon;

#[path = "../private_aura_anchors.rs"]
mod private_aura_anchors;

#[path = "../prof_specs_reminder_consumers.rs"]
mod prof_specs_reminder_consumers;

#[path = "../professions_api.rs"]
mod professions_api;

#[path = "../professions_api_helpers.rs"]
mod professions_api_helpers;

#[path = "../profile_numeric_rule_duration.rs"]
mod profile_numeric_rule_duration;

#[path = "../ptr_combat_audio_manager_consumer.rs"]
mod ptr_combat_audio_manager_consumer;

#[path = "../ptr_edit_mode_enums.rs"]
mod ptr_edit_mode_enums;

#[cfg(feature = "optional-tests")]
#[path = "../ptr_i4_batch2.rs"]
mod ptr_i4_batch2;

#[path = "../ptr_startup_color_difficulty.rs"]
mod ptr_startup_color_difficulty;

#[path = "../ptr_stock_event_registration.rs"]
mod ptr_stock_event_registration;

#[cfg(feature = "optional-tests")]
#[path = "../pvp_talent_native_consumers.rs"]
mod pvp_talent_native_consumers;

#[path = "../quest_abandon_items_legacy.rs"]
mod quest_abandon_items_legacy;

#[path = "../quest_giver_close.rs"]
mod quest_giver_close;

#[path = "../raf_availability_consumer.rs"]
mod raf_availability_consumer;

#[path = "../raid_state_reset.rs"]
mod raid_state_reset;

#[path = "../reputation_api.rs"]
mod reputation_api;

#[path = "../retail_12_0_5_addon_table_freeze.rs"]
mod retail_12_0_5_addon_table_freeze;

#[path = "../retail_secure_token_consumers.rs"]
mod retail_secure_token_consumers;

#[path = "../retail_tooltip_nineslice.rs"]
mod retail_tooltip_nineslice;

#[path = "../retail_visible_ui_17.rs"]
mod retail_visible_ui_17;

#[path = "../retail_visible_ui_9_transactions.rs"]
mod retail_visible_ui_9_transactions;

#[path = "../retirement_successors.rs"]
mod retirement_successors;

#[path = "../scoped_modifier_addon_smoke.rs"]
mod scoped_modifier_addon_smoke;

#[path = "../screenshot.rs"]
mod screenshot;

#[path = "../secret_string_formatting.rs"]
mod secret_string_formatting;

#[path = "../secure_attribute_delegate.rs"]
mod secure_attribute_delegate;

#[path = "../secure_aura_header_helpers.rs"]
mod secure_aura_header_helpers;

#[path = "../secure_hook_target.rs"]
mod secure_hook_target;

#[path = "../securecall_errors.rs"]
mod securecall_errors;

#[path = "../security_api.rs"]
mod security_api;

#[path = "../security_state_drivers.rs"]
mod security_state_drivers;

#[path = "../set_atlas_arguments.rs"]
mod set_atlas_arguments;

#[path = "../soundkit_ig_inventory_rotate_character.rs"]
mod soundkit_ig_inventory_rotate_character;

#[path = "../spell_api.rs"]
mod spell_api;

#[path = "../spell_aura_secrecy.rs"]
mod spell_aura_secrecy;

#[path = "../spell_book_find_spell_relations.rs"]
mod spell_book_find_spell_relations;

#[path = "../spell_state_probes.rs"]
mod spell_state_probes;

#[path = "../spell_usable.rs"]
mod spell_usable;

#[path = "../spellbook_r88m4_consumer_find.rs"]
mod spellbook_r88m4_consumer_find;

#[path = "../spellbook_template_anchors.rs"]
mod spellbook_template_anchors;

#[path = "../startup_api_glue.rs"]
mod startup_api_glue;

#[path = "../startup_targeted_regressions.rs"]
mod startup_targeted_regressions;

#[path = "../store_group_contract.rs"]
mod store_group_contract;

#[path = "../string_format.rs"]
mod string_format;

#[path = "../stub_o_actionbar_help.rs"]
mod stub_o_actionbar_help;

#[path = "../system_api_seeded.rs"]
mod system_api_seeded;

#[path = "../test_camera_tutorial_consumers.rs"]
mod test_camera_tutorial_consumers;

#[path = "../test_guild_panel.rs"]
mod test_guild_panel;

#[path = "../test_keybindings.rs"]
mod test_keybindings;

#[path = "../test_showuipanel_auction_house.rs"]
mod test_showuipanel_auction_house;

#[path = "../texture_methods_port.rs"]
mod texture_methods_port;

#[path = "../timer_async_request_provenance.rs"]
mod timer_async_request_provenance;

#[path = "../tooltip_320_pet_journal.rs"]
mod tooltip_320_pet_journal;

#[path = "../tooltip_allow_empty.rs"]
mod tooltip_allow_empty;

#[path = "../tooltip_buyback_item_index.rs"]
mod tooltip_buyback_item_index;

#[path = "../tooltip_comparison_publication.rs"]
mod tooltip_comparison_publication;

#[path = "../tooltip_data_identity.rs"]
mod tooltip_data_identity;

#[path = "../tooltip_instance_lock.rs"]
mod tooltip_instance_lock;

#[path = "../tooltip_mail.rs"]
mod tooltip_mail;

#[path = "../tooltip_pvp_brawl.rs"]
mod tooltip_pvp_brawl;

#[path = "../tooltip_spell_mount_identifiers.rs"]
mod tooltip_spell_mount_identifiers;

#[path = "../tooltip_toy.rs"]
mod tooltip_toy;

#[path = "../tooltip_trade.rs"]
mod tooltip_trade;

#[path = "../top_level_parent_tooltip_preservation.rs"]
mod top_level_parent_tooltip_preservation;

#[path = "../totem_lifecycle_consumer.rs"]
mod totem_lifecycle_consumer;

#[path = "../tracked_recipes.rs"]
mod tracked_recipes;

#[path = "../transmog_outfit_catalog_inputs.rs"]
mod transmog_outfit_catalog_inputs;

#[path = "../transmog_outfit_world_sources.rs"]
mod transmog_outfit_world_sources;

#[path = "../ui_fix_65.rs"]
mod ui_fix_65;

#[path = "../ui_fix_7_panels.rs"]
mod ui_fix_7_panels;

#[path = "../ui_frame_manager.rs"]
mod ui_frame_manager;

#[path = "../ui_widget_double_state_icon.rs"]
mod ui_widget_double_state_icon;

#[path = "../ui_widget_icon_text_and_background_selector.rs"]
mod ui_widget_icon_text_and_background_selector;

#[path = "../ui_widget_manager_bar_fixtures.rs"]
mod ui_widget_manager_bar_fixtures;

#[path = "../ui_widget_manager_bars_consumer.rs"]
mod ui_widget_manager_bars_consumer;

#[path = "../ui_widget_manager_spell_display.rs"]
mod ui_widget_manager_spell_display;

#[path = "../ui_widget_text_column_row.rs"]
mod ui_widget_text_column_row;

#[path = "../unit_attack_both_hands.rs"]
mod unit_attack_both_hands;

#[path = "../unit_comparison_permissions.rs"]
mod unit_comparison_permissions;

#[path = "../unit_exists_state.rs"]
mod unit_exists_state;

#[path = "../unit_name_secret_tokens.rs"]
mod unit_name_secret_tokens;

#[path = "../unit_stats.rs"]
mod unit_stats;

#[path = "../unit_threat_consumer.rs"]
mod unit_threat_consumer;

#[path = "../userdata_proxy.rs"]
mod userdata_proxy;

#[path = "../viewed_outfit_selection.rs"]
mod viewed_outfit_selection;

#[path = "../visible_ui_17_cancel_aura.rs"]
mod visible_ui_17_cancel_aura;

#[path = "../voice_chat_probes.rs"]
mod voice_chat_probes;

#[path = "../voice_speak_for_me_profile_input.rs"]
mod voice_speak_for_me_profile_input;

#[path = "../voice_transcribing_input.rs"]
mod voice_transcribing_input;

#[path = "../widget_misc_methods.rs"]
mod widget_misc_methods;

#[path = "../widget_type_methods.rs"]
mod widget_type_methods;

#[path = "../workarounds_professions.rs"]
mod workarounds_professions;

#[path = "../workload_gate.rs"]
mod workload_gate;

#[path = "../world_state_requests.rs"]
mod world_state_requests;

#[path = "../wowforever_input_style.rs"]
mod wowforever_input_style;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_name_policy.rs"]
mod wowforever_name_policy;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_profile.rs"]
mod wowforever_profile;

#[path = "../wowforever_table_security.rs"]
mod wowforever_table_security;

#[path = "../wowforever_weapon_enchants.rs"]
mod wowforever_weapon_enchants;

#[path = "../wowless_anonymous_frames.rs"]
mod wowless_anonymous_frames;

#[path = "../wowless_loader_load_order.rs"]
mod wowless_loader_load_order;

#[path = "../wowless_macro.rs"]
mod wowless_macro;

#[path = "../wrath_autocomplete_results.rs"]
mod wrath_autocomplete_results;

#[path = "../wrath_calendar_invite.rs"]
mod wrath_calendar_invite;

#[path = "../wrath_calendar_repeat_options.rs"]
mod wrath_calendar_repeat_options;

#[path = "../wrath_guild_rank_flags.rs"]
mod wrath_guild_rank_flags;

#[path = "../wrath_legacy_lod_apis.rs"]
mod wrath_legacy_lod_apis;

#[path = "../wrath_legacy_lod_arena.rs"]
mod wrath_legacy_lod_arena;

#[path = "../wrath_legacy_lod_arrow.rs"]
mod wrath_legacy_lod_arrow;

#[path = "../wrath_legacy_lod_auction.rs"]
mod wrath_legacy_lod_auction;

#[path = "../wrath_legacy_lod_calendar.rs"]
mod wrath_legacy_lod_calendar;

#[path = "../wrath_legacy_lod_random.rs"]
mod wrath_legacy_lod_random;

#[path = "../wrath_legacy_lod_trade.rs"]
mod wrath_legacy_lod_trade;

#[path = "../wrath_legacy_talent_group_counts.rs"]
mod wrath_legacy_talent_group_counts;

#[path = "../wrath_quest_turn_in.rs"]
mod wrath_quest_turn_in;

#[path = "../wrath_relic_slot.rs"]
mod wrath_relic_slot;

#[path = "../wrath_residual_a.rs"]
mod wrath_residual_a;

#[path = "../wrath_setup_bag_name.rs"]
mod wrath_setup_bag_name;

#[path = "../wrath_setup_tap.rs"]
mod wrath_setup_tap;

#[path = "../wrath_trade_skill_catalog.rs"]
mod wrath_trade_skill_catalog;

#[path = "../wrath_trade_skill_filter_reads.rs"]
mod wrath_trade_skill_filter_reads;

#[path = "../wrath_unitpopup_state.rs"]
mod wrath_unitpopup_state;

#[path = "../wrath_unmasked_friends.rs"]
mod wrath_unmasked_friends;

#[path = "../wrath_unmasked_residuals.rs"]
mod wrath_unmasked_residuals;

#[path = "../xml_load_diagnostics.rs"]
mod xml_load_diagnostics;

#[path = "../xml_mask_child_path.rs"]
mod xml_mask_child_path;

#[path = "../xml_secure_delegates.rs"]
mod xml_secure_delegates;

#[path = "../zone_pvp_info.rs"]
mod zone_pvp_info;
