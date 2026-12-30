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

#[path = "../ace3.rs"]
mod ace3;

#[path = "../achievement_panel_layout.rs"]
mod achievement_panel_layout;

#[path = "../action_bar.rs"]
mod action_bar;

#[path = "../action_button_input_dispatch.rs"]
mod action_button_input_dispatch;

#[path = "../addon_metadata_lookup.rs"]
mod addon_metadata_lookup;

#[path = "../admin_health_power_api.rs"]
mod admin_health_power_api;

#[path = "../admin_party_api.rs"]
mod admin_party_api;

#[path = "../admin_targeting_api.rs"]
mod admin_targeting_api;

#[path = "../ammo_needed.rs"]
mod ammo_needed;

#[path = "../animation_query_lifecycle.rs"]
mod animation_query_lifecycle;

#[path = "../animation_set_target.rs"]
mod animation_set_target;

#[path = "../api_gaps_83_consumers.rs"]
mod api_gaps_83_consumers;

#[path = "../api_surface_wrapped_workaround_gap.rs"]
mod api_surface_wrapped_workaround_gap;

#[path = "../archaeology_keystones.rs"]
mod archaeology_keystones;

#[path = "../arrow_callout_manager.rs"]
mod arrow_callout_manager;

#[path = "../assisted_action_input.rs"]
mod assisted_action_input;

#[path = "../aura_dispel_color_arguments.rs"]
mod aura_dispel_color_arguments;

#[path = "../bag_tooltip_displayed_item.rs"]
mod bag_tooltip_displayed_item;

#[path = "../bags.rs"]
mod bags;

#[cfg(feature = "optional-tests")]
#[path = "../bit_library_perf.rs"]
mod bit_library_perf;

#[path = "../blizzard_auction_house_throttle.rs"]
mod blizzard_auction_house_throttle;

#[path = "../blizzard_auth_challenge_ui_cancel.rs"]
mod blizzard_auth_challenge_ui_cancel;

#[path = "../blizzard_auto_complete_colorblind.rs"]
mod blizzard_auto_complete_colorblind;

#[path = "../blizzard_auto_complete_frames.rs"]
mod blizzard_auto_complete_frames;

#[path = "../blizzard_auto_complete_guild_roster.rs"]
mod blizzard_auto_complete_guild_roster;

#[path = "../blizzard_auto_complete_popup_list_atlas_keys.rs"]
mod blizzard_auto_complete_popup_list_atlas_keys;

#[path = "../blizzard_auto_complete_popup_list_overflow.rs"]
mod blizzard_auto_complete_popup_list_overflow;

#[path = "../blizzard_auto_complete_popup_list_row_enter.rs"]
mod blizzard_auto_complete_popup_list_row_enter;

#[path = "../blizzard_auto_complete_update_no_source.rs"]
mod blizzard_auto_complete_update_no_source;

#[path = "../blizzard_azerite_essence_ui_callback_lifecycle.rs"]
mod blizzard_azerite_essence_ui_callback_lifecycle;

#[path = "../blizzard_azerite_essence_ui_dependency_lines_drawn.rs"]
mod blizzard_azerite_essence_ui_dependency_lines_drawn;

#[path = "../blizzard_azerite_essence_ui_event_dispatch_table.rs"]
mod blizzard_azerite_essence_ui_event_dispatch_table;

#[path = "../blizzard_azerite_essence_ui_refresh_milestones.rs"]
mod blizzard_azerite_essence_ui_refresh_milestones;

#[path = "../blizzard_azerite_essence_ui_should_open_bags.rs"]
mod blizzard_azerite_essence_ui_should_open_bags;

#[path = "../blizzard_azerite_essence_ui_try_show_gating.rs"]
mod blizzard_azerite_essence_ui_try_show_gating;

#[path = "../blizzard_azerite_respec_ui_no_lua_errors.rs"]
mod blizzard_azerite_respec_ui_no_lua_errors;

#[path = "../blizzard_azerite_respec_ui_update_money_reads_cost.rs"]
mod blizzard_azerite_respec_ui_update_money_reads_cost;

#[path = "../blizzard_catalog_shop_shared_util_loads.rs"]
mod blizzard_catalog_shop_shared_util_loads;

#[path = "../blizzard_class_trial_loads.rs"]
mod blizzard_class_trial_loads;

#[path = "../blizzard_collections_loads.rs"]
mod blizzard_collections_loads;

#[path = "../blizzard_combat_log_loads.rs"]
mod blizzard_combat_log_loads;

#[path = "../blizzard_combat_text_loads.rs"]
mod blizzard_combat_text_loads;

#[path = "../blizzard_commentator_loads.rs"]
mod blizzard_commentator_loads;

#[path = "../blizzard_deprecated_action_bar_loads.rs"]
mod blizzard_deprecated_action_bar_loads;

#[path = "../blizzard_deprecated_arena_ui_loads.rs"]
mod blizzard_deprecated_arena_ui_loads;

#[path = "../blizzard_deprecated_combat_log_loads.rs"]
mod blizzard_deprecated_combat_log_loads;

#[path = "../blizzard_deprecated_instance_encounter_loads.rs"]
mod blizzard_deprecated_instance_encounter_loads;

#[path = "../blizzard_encounter_warnings_loads.rs"]
mod blizzard_encounter_warnings_loads;

#[path = "../blizzard_friends_frame_loads.rs"]
mod blizzard_friends_frame_loads;

#[path = "../blizzard_garrison_base_loads.rs"]
mod blizzard_garrison_base_loads;

#[path = "../blizzard_generic_trait_ui_loads.rs"]
mod blizzard_generic_trait_ui_loads;

#[path = "../blizzard_glue_collections_loads.rs"]
mod blizzard_glue_collections_loads;

#[path = "../blizzard_housing_inspect_mode_ui_loads.rs"]
mod blizzard_housing_inspect_mode_ui_loads;

#[path = "../blizzard_kiosk_loads.rs"]
mod blizzard_kiosk_loads;

#[path = "../blizzard_matchmaking_queue_display_loads.rs"]
mod blizzard_matchmaking_queue_display_loads;

#[path = "../blizzard_micro_menu_loads.rs"]
mod blizzard_micro_menu_loads;

#[path = "../blizzard_money_receipt_loads.rs"]
mod blizzard_money_receipt_loads;

#[path = "../blizzard_move_pad_loads.rs"]
mod blizzard_move_pad_loads;

#[path = "../blizzard_new_player_experience_loads.rs"]
mod blizzard_new_player_experience_loads;

#[path = "../blizzard_order_hall_ui_loads.rs"]
mod blizzard_order_hall_ui_loads;

#[path = "../blizzard_professions_customer_orders_loads.rs"]
mod blizzard_professions_customer_orders_loads;

#[path = "../blizzard_professions_loads.rs"]
mod blizzard_professions_loads;

#[path = "../blizzard_report_frame_glue_loads.rs"]
mod blizzard_report_frame_glue_loads;

#[path = "../blizzard_rpe_turn_strafe_loads.rs"]
mod blizzard_rpe_turn_strafe_loads;

#[path = "../blizzard_settings_definitions_shared_loads.rs"]
mod blizzard_settings_definitions_shared_loads;

#[path = "../blizzard_shared_talent_ui_loads.rs"]
mod blizzard_shared_talent_ui_loads;

#[path = "../blizzard_soulbinds_loads.rs"]
mod blizzard_soulbinds_loads;

#[path = "../blizzard_spell_diminish_ui_loads.rs"]
mod blizzard_spell_diminish_ui_loads;

#[path = "../blizzard_spell_pick_up_indicator_loads.rs"]
mod blizzard_spell_pick_up_indicator_loads;

#[path = "../blizzard_spell_search_loads.rs"]
mod blizzard_spell_search_loads;

#[path = "../blizzard_subscription_interstitial_ui_loads.rs"]
mod blizzard_subscription_interstitial_ui_loads;

#[path = "../blizzard_ui_blizzard_ardenweald_gardening.rs"]
mod blizzard_ui_blizzard_ardenweald_gardening;

#[path = "../blizzard_ui_frame_manager_loads.rs"]
mod blizzard_ui_frame_manager_loads;

#[path = "../blizzard_warfronts_party_pose_ui_loads.rs"]
mod blizzard_warfronts_party_pose_ui_loads;

#[path = "../blizzard_weekly_rewards_util_loads.rs"]
mod blizzard_weekly_rewards_util_loads;

#[path = "../blizzard_wow_token_ui_loads.rs"]
mod blizzard_wow_token_ui_loads;

#[path = "../c_action_bar_input_probes.rs"]
mod c_action_bar_input_probes;

#[path = "../c_arrow_callout_manager.rs"]
mod c_arrow_callout_manager;

#[path = "../c_calendar_defaults_probes.rs"]
mod c_calendar_defaults_probes;

#[path = "../c_chat_bubbles_probes.rs"]
mod c_chat_bubbles_probes;

#[path = "../c_encounter_journal_probes.rs"]
mod c_encounter_journal_probes;

#[path = "../c_player_info_probes.rs"]
mod c_player_info_probes;

#[path = "../c_prof_specs_get_children_for_path.rs"]
mod c_prof_specs_get_children_for_path;

#[path = "../c_prof_specs_get_state_for_path.rs"]
mod c_prof_specs_get_state_for_path;

#[path = "../c_quest_log_probes.rs"]
mod c_quest_log_probes;

#[path = "../c_quest_log_rewards.rs"]
mod c_quest_log_rewards;

#[path = "../c_shapeshift_globals.rs"]
mod c_shapeshift_globals;

#[path = "../c_summon_info_probes.rs"]
mod c_summon_info_probes;

#[path = "../calendar_day_events.rs"]
mod calendar_day_events;

#[path = "../catalog_shop.rs"]
mod catalog_shop;

#[path = "../cf2_club_unread.rs"]
mod cf2_club_unread;

#[path = "../cf2_pet_identity_consumers.rs"]
mod cf2_pet_identity_consumers;

#[path = "../cf2_petbattle_identity.rs"]
mod cf2_petbattle_identity;

#[path = "../cf2_pvpmap.rs"]
mod cf2_pvpmap;

#[path = "../cf2_supertrack_consumers.rs"]
mod cf2_supertrack_consumers;

#[path = "../challenge_mode_run.rs"]
mod challenge_mode_run;

#[path = "../channel_blizzard.rs"]
mod channel_blizzard;

#[path = "../cinematic_globals.rs"]
mod cinematic_globals;

#[path = "../classic_barber_shop_panel.rs"]
mod classic_barber_shop_panel;

#[path = "../classic_enums.rs"]
mod classic_enums;

#[path = "../classic_event_lists.rs"]
mod classic_event_lists;

#[path = "../classic_profession_panels.rs"]
mod classic_profession_panels;

#[path = "../classic_secret_policy.rs"]
mod classic_secret_policy;

#[path = "../classic_settings_registration.rs"]
mod classic_settings_registration;

#[path = "../classic_startup_b.rs"]
mod classic_startup_b;

#[path = "../classic_talent_panel.rs"]
mod classic_talent_panel;

#[path = "../cli_class_spec.rs"]
mod cli_class_spec;

#[path = "../client_color_rows.rs"]
mod client_color_rows;

#[path = "../collections_escape.rs"]
mod collections_escape;

#[path = "../combat_log_event_filters.rs"]
mod combat_log_event_filters;

#[path = "../combat_log_history.rs"]
mod combat_log_history;

#[path = "../combat_text_event_consumer.rs"]
mod combat_text_event_consumer;

#[path = "../console_commands.rs"]
mod console_commands;

#[path = "../container_item_quest_metadata.rs"]
mod container_item_quest_metadata;

#[path = "../cooldown_countdown_formatter.rs"]
mod cooldown_countdown_formatter;

#[path = "../cooldown_probes.rs"]
mod cooldown_probes;

#[path = "../crafted_quality_item_button.rs"]
mod crafted_quality_item_button;

#[path = "../create_forbidden_frame.rs"]
mod create_forbidden_frame;

#[cfg(feature = "optional-tests")]
#[path = "../create_frame_perf.rs"]
mod create_frame_perf;

#[path = "../death_release_consumers.rs"]
mod death_release_consumers;

#[path = "../delve_instance_state.rs"]
mod delve_instance_state;

#[path = "../dropdown_api.rs"]
mod dropdown_api;

#[path = "../durability_host_inputs.rs"]
mod durability_host_inputs;

#[path = "../edit_mode_cli.rs"]
mod edit_mode_cli;

#[path = "../edit_mode_profile_registration.rs"]
mod edit_mode_profile_registration;

#[path = "../edit_mode_save.rs"]
mod edit_mode_save;

#[path = "../editbox_cursor_layout.rs"]
mod editbox_cursor_layout;

#[path = "../encounter_event_color_trigger.rs"]
mod encounter_event_color_trigger;

#[path = "../encounter_timeline_tracks.rs"]
mod encounter_timeline_tracks;

#[path = "../equipment_api.rs"]
mod equipment_api;

#[path = "../fontstring_baseline.rs"]
mod fontstring_baseline;

#[path = "../fontstring_smooth_scaling.rs"]
mod fontstring_smooth_scaling;

#[path = "../forbidden_aspect_creation.rs"]
mod forbidden_aspect_creation;

#[path = "../forever_api_gaps_25.rs"]
mod forever_api_gaps_25;

#[path = "../forever_api_gaps_27.rs"]
mod forever_api_gaps_27;

#[path = "../forever_bank_reagents.rs"]
mod forever_bank_reagents;

#[path = "../forever_battleground_scoreboard.rs"]
mod forever_battleground_scoreboard;

#[path = "../forever_bug_capture.rs"]
mod forever_bug_capture;

#[path = "../forever_camelot_spellbook.rs"]
mod forever_camelot_spellbook;

#[path = "../forever_camera_tutorial_consumers.rs"]
mod forever_camera_tutorial_consumers;

#[path = "../forever_character_creation_seen.rs"]
mod forever_character_creation_seen;

#[path = "../forever_club_consumer.rs"]
mod forever_club_consumer;

#[path = "../forever_delves_cvar_migration.rs"]
mod forever_delves_cvar_migration;

#[path = "../forever_formatting_provider_consumers.rs"]
mod forever_formatting_provider_consumers;

#[path = "../forever_guid_is_player.rs"]
mod forever_guid_is_player;

#[path = "../forever_item_transmog_consumers.rs"]
mod forever_item_transmog_consumers;

#[path = "../forever_movie_presence.rs"]
mod forever_movie_presence;

#[path = "../forever_permanent_channels.rs"]
mod forever_permanent_channels;

#[path = "../forever_quest_timers.rs"]
mod forever_quest_timers;

#[path = "../forever_reagent_quality_consumer.rs"]
mod forever_reagent_quality_consumer;

#[cfg(feature = "client-wowforever")]
#[warn(dead_code, unused_imports)]
#[path = "../../patch-tests/forever_runtime_contracts.rs"]
mod forever_runtime_contracts;

#[path = "../forever_secure_state_dispatch.rs"]
mod forever_secure_state_dispatch;

#[path = "../forever_shim_retirement.rs"]
mod forever_shim_retirement;

#[path = "../forever_spell_count_consumer.rs"]
mod forever_spell_count_consumer;

#[path = "../forever_talent_info.rs"]
mod forever_talent_info;

#[path = "../forever_trait_group_currency.rs"]
mod forever_trait_group_currency;

#[path = "../forever_widget_recognition.rs"]
mod forever_widget_recognition;

#[path = "../format_utf8_consumer.rs"]
mod format_utf8_consumer;

#[path = "../frame_helper_bootstrap_boundaries.rs"]
mod frame_helper_bootstrap_boundaries;

#[path = "../frame_helper_owner_preservation.rs"]
mod frame_helper_owner_preservation;

#[path = "../frame_position_replay.rs"]
mod frame_position_replay;

#[path = "../friends_panel.rs"]
mod friends_panel;

#[path = "../game_rules.rs"]
mod game_rules;

#[path = "../garrison_mission_npc_forever.rs"]
mod garrison_mission_npc_forever;

#[cfg(feature = "optional-tests")]
#[path = "../generated_data_refresh_coverage.rs"]
mod generated_data_refresh_coverage;

#[path = "../get_money_string.rs"]
mod get_money_string;

#[cfg(feature = "optional-tests")]
#[path = "../global_function_diff_coverage.rs"]
mod global_function_diff_coverage;

#[path = "../global_slot_semantics.rs"]
mod global_slot_semantics;

#[path = "../globals_legacy_quest_blobs.rs"]
mod globals_legacy_quest_blobs;

#[path = "../glue_game_mode_display.rs"]
mod glue_game_mode_display;

#[path = "../glue_startup_scope.rs"]
mod glue_startup_scope;

#[path = "../guild_membership_queries.rs"]
mod guild_membership_queries;

#[path = "../heirloom_probes.rs"]
mod heirloom_probes;

#[path = "../hero_talents_render_visual.rs"]
mod hero_talents_render_visual;

#[path = "../housing_catalog.rs"]
mod housing_catalog;

#[path = "../housing_current_house_info.rs"]
mod housing_current_house_info;

#[path = "../housing_service_and_editor_input.rs"]
mod housing_service_and_editor_input;

#[path = "../housing_settings_requests.rs"]
mod housing_settings_requests;

#[path = "../i13_admin_target_consumer.rs"]
mod i13_admin_target_consumer;

#[path = "../intl_string_matches.rs"]
mod intl_string_matches;

#[path = "../inventory_purchase_getters.rs"]
mod inventory_purchase_getters;

#[path = "../issecurevariable_native_contract.rs"]
mod issecurevariable_native_contract;

#[path = "../item_contains_spec_api.rs"]
mod item_contains_spec_api;

#[path = "../item_equipped_type_presence.rs"]
mod item_equipped_type_presence;

#[path = "../item_guid_queries.rs"]
mod item_guid_queries;

#[path = "../item_quality_color.rs"]
mod item_quality_color;

#[path = "../item_upgrade_admin_reagent_count.rs"]
mod item_upgrade_admin_reagent_count;

#[path = "../item_use_confirmation_api.rs"]
mod item_use_confirmation_api;

#[path = "../item_use_spell.rs"]
mod item_use_spell;

#[path = "../keep_models_82_currency.rs"]
mod keep_models_82_currency;

#[path = "../keep_models_87.rs"]
mod keep_models_87;

#[path = "../keep_models_88.rs"]
mod keep_models_88;

#[path = "../lfd_lock_requests.rs"]
mod lfd_lock_requests;

#[path = "../libstub.rs"]
mod libstub;

#[path = "../limited_listfile.rs"]
mod limited_listfile;

#[path = "../lua_api_boundary.rs"]
mod lua_api_boundary;

#[path = "../lua_error_cli.rs"]
mod lua_error_cli;

#[path = "../major_faction_renown_info.rs"]
mod major_faction_renown_info;

#[path = "../map_canvas_pins.rs"]
mod map_canvas_pins;

#[path = "../merchant_cursor_presentation.rs"]
mod merchant_cursor_presentation;

#[path = "../merchant_filter.rs"]
mod merchant_filter;

#[path = "../mists_auction_house_panel.rs"]
mod mists_auction_house_panel;

#[path = "../mists_battlefield_vehicles.rs"]
mod mists_battlefield_vehicles;

#[path = "../mists_cast_colors.rs"]
mod mists_cast_colors;

#[path = "../mists_cast_fade.rs"]
mod mists_cast_fade;

#[path = "../mists_character_panel.rs"]
mod mists_character_panel;

#[path = "../mists_currency_token_ui_panel.rs"]
mod mists_currency_token_ui_panel;

#[path = "../mists_glyph_mastery_tooltips.rs"]
mod mists_glyph_mastery_tooltips;

#[path = "../mists_lazy_load_panels.rs"]
mod mists_lazy_load_panels;

#[path = "../mists_lfg_lfr_panel.rs"]
mod mists_lfg_lfr_panel;

#[cfg(feature = "optional-tests")]
#[path = "../mists_panel_artifact_logs.rs"]
mod mists_panel_artifact_logs;

#[path = "../mists_quest_alpha_gradient_characterization.rs"]
mod mists_quest_alpha_gradient_characterization;

#[path = "../mists_spellbook_panel.rs"]
mod mists_spellbook_panel;

#[path = "../mists_trade_skill_api.rs"]
mod mists_trade_skill_api;

#[path = "../mists_world_map_opacity.rs"]
mod mists_world_map_opacity;

#[path = "../model_scene_actor_file_id.rs"]
mod model_scene_actor_file_id;

#[path = "../model_scene_transition_to_model_scene_id.rs"]
mod model_scene_transition_to_model_scene_id;

#[path = "../named_binding_dispatch.rs"]
mod named_binding_dispatch;

#[path = "../objective_tracker_dirty.rs"]
mod objective_tracker_dirty;

#[cfg(feature = "optional-tests")]
#[path = "../objective_tracker_quest_header_retire.rs"]
mod objective_tracker_quest_header_retire;

#[path = "../objective_tracker_titles.rs"]
mod objective_tracker_titles;

#[path = "../outfit_action_command.rs"]
mod outfit_action_command;

#[path = "../p1207_b15_encounter_end.rs"]
mod p1207_b15_encounter_end;

#[path = "../p1207_housing_door.rs"]
mod p1207_housing_door;

#[path = "../p1207_remaining_model_unit_guid.rs"]
mod p1207_remaining_model_unit_guid;

#[path = "../party_buff_distribution.rs"]
mod party_buff_distribution;

#[path = "../party_frame_tree.rs"]
mod party_frame_tree;

#[path = "../party_invite.rs"]
mod party_invite;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_5_cached_surfaces.rs"]
mod patch_10_0_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_5_publication_fixes.rs"]
mod patch_10_0_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_0_publication_sweep.rs"]
mod patch_10_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_2_publication_sweep.rs"]
mod patch_11_0_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_7_publication_fixes.rs"]
mod patch_11_0_7_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_2_0_publication_sweep.rs"]
mod patch_11_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_2_7_retirement.rs"]
mod patch_11_2_7_retirement;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_models.rs"]
mod patch_12_0_1_models;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_transmog.rs"]
mod patch_12_0_1_transmog;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_pending_party.rs"]
mod patch_12_0_5_pending_party;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_filters.rs"]
mod patch_12_1_0_aura_filters;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_groups.rs"]
mod patch_12_1_0_aura_groups;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_size_changed.rs"]
mod patch_12_1_0_aura_size_changed;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_managed_aura_groups.rs"]
mod patch_12_1_0_managed_aura_groups;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_managed_aura_layout.rs"]
mod patch_12_1_0_managed_aura_layout;

#[cfg(feature = "client-wowforever")]
#[warn(dead_code, unused_imports)]
#[path = "../../patch-tests/patch_1_60_1_source_model.rs"]
mod patch_1_60_1_source_model;

#[path = "../patch_3_0_8_publication_sweep.rs"]
mod patch_3_0_8_publication_sweep;

#[path = "../patch_3_4_1_factory.rs"]
mod patch_3_4_1_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_0_4_publication_sweep.rs"]
mod patch_5_0_4_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_7_publication_sweep.rs"]
mod patch_5_4_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_5_1_publication_sweep.rs"]
mod patch_5_5_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_2_0_publication_sweep.rs"]
mod patch_6_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_2_2_publication_sweep.rs"]
mod patch_6_2_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_2_0_publication_sweep.rs"]
mod patch_7_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_0_calendar_compare.rs"]
mod patch_8_1_0_calendar_compare;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_0_publication_sweep.rs"]
mod patch_9_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_5_cached_surfaces.rs"]
mod patch_9_1_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_5_publication_fixes.rs"]
mod patch_9_1_5_publication_fixes;

#[path = "../path_control_point.rs"]
mod path_control_point;

#[path = "../pending_transmog_cost.rs"]
mod pending_transmog_cost;

#[cfg(feature = "gui")]
#[path = "../perf/create_frame.rs"]
pub(crate) mod perf_create_frame;

#[cfg(feature = "gui")]
#[path = "../perf/template_create.rs"]
pub(crate) mod perf_template_create;

#[path = "../pet_assist_consumer.rs"]
mod pet_assist_consumer;

#[path = "../ping_cooldown_interval.rs"]
mod ping_cooldown_interval;

#[path = "../professions_book_layout.rs"]
mod professions_book_layout;

#[path = "../ptr_pinned_constants.rs"]
mod ptr_pinned_constants;

#[path = "../ptr_quest_currency_hover.rs"]
mod ptr_quest_currency_hover;

#[path = "../pvp_available_brawl_consumer.rs"]
mod pvp_available_brawl_consumer;

#[path = "../pvp_info.rs"]
mod pvp_info;

#[path = "../pvp_reward_consumers.rs"]
mod pvp_reward_consumers;

#[path = "../pvp_talent_state.rs"]
mod pvp_talent_state;

#[path = "../quest_abandon_membership.rs"]
mod quest_abandon_membership;

#[path = "../quest_async.rs"]
mod quest_async;

#[path = "../quest_background_material.rs"]
mod quest_background_material;

#[path = "../quest_currency_war_mode.rs"]
mod quest_currency_war_mode;

#[cfg(feature = "optional-tests")]
#[path = "../quest_helper_load_ownership.rs"]
mod quest_helper_load_ownership;

#[path = "../quest_objective_progress.rs"]
mod quest_objective_progress;

#[path = "../quest_progress_requirements.rs"]
mod quest_progress_requirements;

#[path = "../quest_readiness_scope.rs"]
mod quest_readiness_scope;

#[path = "../quest_reward_currency_panel.rs"]
mod quest_reward_currency_panel;

#[path = "../quest_turn_in_model.rs"]
mod quest_turn_in_model;

#[path = "../raid_roster_identity_followups.rs"]
mod raid_roster_identity_followups;

#[path = "../ranked_spell_names.rs"]
mod ranked_spell_names;

#[path = "../recent_allies_enabled_consumer.rs"]
mod recent_allies_enabled_consumer;

#[path = "../recipe_craftable_bag_refresh.rs"]
mod recipe_craftable_bag_refresh;

#[path = "../render_order_support.rs"]
mod render_order_support;

#[path = "../reset_set_merchant_filter.rs"]
mod reset_set_merchant_filter;

#[path = "../resistance_percent.rs"]
mod resistance_percent;

#[path = "../restricted_environment_imports.rs"]
mod restricted_environment_imports;

#[path = "../restricted_event_registration.rs"]
mod restricted_event_registration;

#[path = "../retail_12_0_5_partial_104_114.rs"]
mod retail_12_0_5_partial_104_114;

#[path = "../retail_70448_identity.rs"]
mod retail_70448_identity;

#[path = "../retail_ui84_panels.rs"]
mod retail_ui84_panels;

#[path = "../retail_visible_ui_61.rs"]
mod retail_visible_ui_61;

#[path = "../retail_visible_ui_9.rs"]
mod retail_visible_ui_9;

#[path = "../rilua_error_recovery.rs"]
mod rilua_error_recovery;

#[path = "../rilua_rows.rs"]
mod rilua_rows;

#[path = "../runtime_set_parent_key.rs"]
mod runtime_set_parent_key;

#[path = "../sandbox_dangerous_globals.rs"]
mod sandbox_dangerous_globals;

#[path = "../scenario_info.rs"]
mod scenario_info;

#[cfg(feature = "optional-tests")]
#[path = "../screen_clamp_q3.rs"]
mod screen_clamp_q3;

#[path = "../seconds_formatter_configuration.rs"]
mod seconds_formatter_configuration;

#[path = "../secure_legacy_unit_globals_retire_96.rs"]
mod secure_legacy_unit_globals_retire_96;

#[path = "../server_snapshot_import.rs"]
mod server_snapshot_import;

#[path = "../settings_bootstrap_boundaries.rs"]
mod settings_bootstrap_boundaries;

#[path = "../special_event_brawl.rs"]
mod special_event_brawl;

#[path = "../special_event_brawl_api.rs"]
mod special_event_brawl_api;

#[path = "../spell_book_cast_count.rs"]
mod spell_book_cast_count;

#[path = "../spell_cast_count_early_policy.rs"]
mod spell_cast_count_early_policy;

#[path = "../spell_casting.rs"]
mod spell_casting;

#[path = "../spellbook_catalog_projections.rs"]
mod spellbook_catalog_projections;

#[path = "../spellbook_change_events.rs"]
mod spellbook_change_events;

#[path = "../spellbook_r88m4_aliases.rs"]
mod spellbook_r88m4_aliases;

#[path = "../spellbook_r88m4_legacy_security.rs"]
mod spellbook_r88m4_legacy_security;

#[path = "../startup_api_events.rs"]
mod startup_api_events;

#[path = "../startup_api_stubs.rs"]
mod startup_api_stubs;

#[path = "../startup_collection_regressions.rs"]
mod startup_collection_regressions;

#[path = "../stock_residual_roots.rs"]
mod stock_residual_roots;

#[path = "../stub_f_uimap_point_ownership.rs"]
mod stub_f_uimap_point_ownership;

#[path = "../stub_j_selected_name.rs"]
mod stub_j_selected_name;

#[path = "../stub_o_lua_owned_helpers.rs"]
mod stub_o_lua_owned_helpers;

#[path = "../super_track_setters.rs"]
mod super_track_setters;

#[path = "../syndicator_addon_loaded.rs"]
mod syndicator_addon_loaded;

#[path = "../task_quest_tracker.rs"]
mod task_quest_tracker;

#[path = "../test_showuipanel_lod.rs"]
mod test_showuipanel_lod;

#[path = "../test_showuipanel_lod_fixtures.rs"]
mod test_showuipanel_lod_fixtures;

#[path = "../test_showuipanel_lod_player_spells.rs"]
mod test_showuipanel_lod_player_spells;

#[path = "../test_showuipanel_lod_player_spells_flipbook.rs"]
mod test_showuipanel_lod_player_spells_flipbook;

#[path = "../test_showuipanel_toggles.rs"]
mod test_showuipanel_toggles;

#[path = "../texture_rotation_state.rs"]
mod texture_rotation_state;

#[path = "../tooltip_hover.rs"]
mod tooltip_hover;

#[path = "../tooltip_hover_render.rs"]
mod tooltip_hover_render;

#[path = "../tooltip_item_context.rs"]
mod tooltip_item_context;

#[path = "../tooltip_item_descriptor.rs"]
mod tooltip_item_descriptor;

#[path = "../tooltip_item_getter_audit.rs"]
mod tooltip_item_getter_audit;

#[path = "../tooltip_item_r80.rs"]
mod tooltip_item_r80;

#[path = "../tooltip_measured_row_heights.rs"]
mod tooltip_measured_row_heights;

#[path = "../tooltip_merchant_cost_item.rs"]
mod tooltip_merchant_cost_item;

#[path = "../tooltip_separator_u1.rs"]
mod tooltip_separator_u1;

#[path = "../tooltip_spell_r81.rs"]
mod tooltip_spell_r81;

#[path = "../tooltip_talent.rs"]
mod tooltip_talent;

#[path = "../tooltip_text.rs"]
mod tooltip_text;

#[path = "../tooltip_unit_debuff_forever.rs"]
mod tooltip_unit_debuff_forever;

#[path = "../tooltip_weekly_reward.rs"]
mod tooltip_weekly_reward;

#[path = "../ui_parent_globals.rs"]
mod ui_parent_globals;

#[path = "../ui_widget_double_icon_and_text.rs"]
mod ui_widget_double_icon_and_text;

#[path = "../ui_widget_double_status_bar.rs"]
mod ui_widget_double_status_bar;

#[path = "../ui_widget_icon_text_and_background.rs"]
mod ui_widget_icon_text_and_background;

#[path = "../ui_widget_icon_text_and_currencies_selector.rs"]
mod ui_widget_icon_text_and_currencies_selector;

#[path = "../ui_widget_scenario_currencies.rs"]
mod ui_widget_scenario_currencies;

#[path = "../ui_widget_scenario_delves.rs"]
mod ui_widget_scenario_delves;

#[path = "../ui_widget_stacked_resource.rs"]
mod ui_widget_stacked_resource;

#[path = "../ui_widget_zone_control.rs"]
mod ui_widget_zone_control;

#[path = "../uiparent_onupdate_worklists.rs"]
mod uiparent_onupdate_worklists;

#[path = "../unit_cast_durations.rs"]
mod unit_cast_durations;

#[path = "../unit_token_identity_secrecy.rs"]
mod unit_token_identity_secrecy;

#[path = "../user_defaults_batch2.rs"]
mod user_defaults_batch2;

#[path = "../user_defaults_batch2_ptr.rs"]
mod user_defaults_batch2_ptr;

#[path = "../visible_ui_17_combat_log.rs"]
mod visible_ui_17_combat_log;

#[path = "../visible_ui_defects.rs"]
mod visible_ui_defects;

#[path = "../widget_slider.rs"]
mod widget_slider;

#[path = "../world_quest_api.rs"]
mod world_quest_api;

#[path = "../world_raid_marker_consumer.rs"]
mod world_raid_marker_consumer;

#[path = "../wowforever_batch5_surface.rs"]
mod wowforever_batch5_surface;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_gamepad_constants.rs"]
mod wowforever_gamepad_constants;

#[path = "../wowforever_quest_difficulty.rs"]
mod wowforever_quest_difficulty;

#[path = "../wowforever_quest_header_consumer.rs"]
mod wowforever_quest_header_consumer;

#[path = "../wowforever_quest_offer_existing.rs"]
mod wowforever_quest_offer_existing;

#[path = "../wowforever_quest_watch_membership.rs"]
mod wowforever_quest_watch_membership;

#[path = "../wowforever_quest_watch_projection.rs"]
mod wowforever_quest_watch_projection;

#[path = "../wowforever_round_layout.rs"]
mod wowforever_round_layout;

#[path = "../wowforever_stable_reads.rs"]
mod wowforever_stable_reads;

#[path = "../wowforever_texture_metatable.rs"]
mod wowforever_texture_metatable;

#[path = "../wowlabs_matchmaking.rs"]
mod wowlabs_matchmaking;

#[path = "../wrath_achievement_catalog.rs"]
mod wrath_achievement_catalog;

#[path = "../wrath_chat_filters.rs"]
mod wrath_chat_filters;

#[path = "../wrath_death_dialog.rs"]
mod wrath_death_dialog;

#[path = "../wrath_friends_legacy_contract.rs"]
mod wrath_friends_legacy_contract;

#[path = "../wrath_key_bindings.rs"]
mod wrath_key_bindings;

#[path = "../wrath_legacy_sound.rs"]
mod wrath_legacy_sound;

#[path = "../wrath_panel_boundaries.rs"]
mod wrath_panel_boundaries;

#[path = "../wrath_quest_abandon.rs"]
mod wrath_quest_abandon;

#[path = "../wrath_quest_log_panel.rs"]
mod wrath_quest_log_panel;

#[path = "../wrath_spellbook_catalog.rs"]
mod wrath_spellbook_catalog;

#[path = "../wrath_startup_boolean_consumers.rs"]
mod wrath_startup_boolean_consumers;

#[path = "../wrath_world_trade.rs"]
mod wrath_world_trade;

#[path = "../xml_parsing.rs"]
mod xml_parsing;

#[path = "../zone_ability.rs"]
mod zone_ability;
