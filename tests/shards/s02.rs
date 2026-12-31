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

#[path = "../abbreviated_number_formatter.rs"]
mod abbreviated_number_formatter;

#[path = "../account_type_consumers.rs"]
mod account_type_consumers;

#[path = "../achievement_telemetry.rs"]
mod achievement_telemetry;

#[path = "../addon_api.rs"]
mod addon_api;

#[path = "../animation_group_state.rs"]
mod animation_group_state;

#[path = "../animation_path_targets.rs"]
mod animation_path_targets;

#[path = "../api_gaps_33_collections.rs"]
mod api_gaps_33_collections;

#[path = "../api_gaps_33_covenant.rs"]
mod api_gaps_33_covenant;

#[path = "../api_gaps_45_consumers.rs"]
mod api_gaps_45_consumers;

#[path = "../api_gaps_76.rs"]
mod api_gaps_76;

#[path = "../archaeology_close_research.rs"]
mod archaeology_close_research;

#[path = "../arena_crowd_control_spell.rs"]
mod arena_crowd_control_spell;

#[path = "../auth_challenge_dialog.rs"]
mod auth_challenge_dialog;

#[path = "../bag_slot_changes.rs"]
mod bag_slot_changes;

#[path = "../black_market_events.rs"]
mod black_market_events;

#[path = "../blizzard_auction_house_categories_list.rs"]
mod blizzard_auction_house_categories_list;

#[path = "../blizzard_auction_house_globals.rs"]
mod blizzard_auction_house_globals;

#[path = "../blizzard_auction_house_tab_switch.rs"]
mod blizzard_auction_house_tab_switch;

#[path = "../blizzard_auth_challenge_ui_frames.rs"]
mod blizzard_auth_challenge_ui_frames;

#[path = "../blizzard_auth_challenge_ui_strings.rs"]
mod blizzard_auth_challenge_ui_strings;

#[path = "../blizzard_auto_complete_focus_lost.rs"]
mod blizzard_auto_complete_focus_lost;

#[path = "../blizzard_auto_complete_popup_list_globals.rs"]
mod blizzard_auto_complete_popup_list_globals;

#[path = "../blizzard_auto_complete_popup_list_load.rs"]
mod blizzard_auto_complete_popup_list_load;

#[path = "../blizzard_auto_complete_popup_list_no_callback.rs"]
mod blizzard_auto_complete_popup_list_no_callback;

#[path = "../blizzard_auto_complete_popup_list_select_direct.rs"]
mod blizzard_auto_complete_popup_list_select_direct;

#[path = "../blizzard_auto_complete_realm_appending.rs"]
mod blizzard_auto_complete_realm_appending;

#[path = "../blizzard_auto_complete_templates.rs"]
mod blizzard_auto_complete_templates;

#[path = "../blizzard_azerite_essence_ui_dependency_chain.rs"]
mod blizzard_azerite_essence_ui_dependency_chain;

#[path = "../blizzard_azerite_essence_ui_essence_list_update.rs"]
mod blizzard_azerite_essence_ui_essence_list_update;

#[path = "../blizzard_azerite_essence_ui_loads.rs"]
mod blizzard_azerite_essence_ui_loads;

#[path = "../blizzard_azerite_respec_ui_atlases_resolve.rs"]
mod blizzard_azerite_respec_ui_atlases_resolve;

#[path = "../blizzard_azerite_respec_ui_item_slot_drag_populates.rs"]
mod blizzard_azerite_respec_ui_item_slot_drag_populates;

#[path = "../blizzard_azerite_respec_ui_on_show_plays_sound.rs"]
mod blizzard_azerite_respec_ui_on_show_plays_sound;

#[path = "../blizzard_azerite_respec_ui_set_respec_item_validates.rs"]
mod blizzard_azerite_respec_ui_set_respec_item_validates;

#[path = "../blizzard_battlefield_map_loads.rs"]
mod blizzard_battlefield_map_loads;

#[path = "../blizzard_bnet_loads.rs"]
mod blizzard_bnet_loads;

#[path = "../blizzard_chat_frame_loads.rs"]
mod blizzard_chat_frame_loads;

#[path = "../blizzard_covenant_renown_loads.rs"]
mod blizzard_covenant_renown_loads;

#[path = "../blizzard_customization_ui_loads.rs"]
mod blizzard_customization_ui_loads;

#[path = "../blizzard_declension_frame_glue_loads.rs"]
mod blizzard_declension_frame_glue_loads;

#[path = "../blizzard_deprecated_battle_net_loads.rs"]
mod blizzard_deprecated_battle_net_loads;

#[path = "../blizzard_deprecated_specialization_loads.rs"]
mod blizzard_deprecated_specialization_loads;

#[path = "../blizzard_event_trace_loads.rs"]
mod blizzard_event_trace_loads;

#[path = "../blizzard_fonts_shared_loads.rs"]
mod blizzard_fonts_shared_loads;

#[path = "../blizzard_frame_xml_loads.rs"]
mod blizzard_frame_xml_loads;

#[path = "../blizzard_game_mode_select_loads.rs"]
mod blizzard_game_mode_select_loads;

#[path = "../blizzard_game_tooltip_loads.rs"]
mod blizzard_game_tooltip_loads;

#[path = "../blizzard_glue_stubs_loads.rs"]
mod blizzard_glue_stubs_loads;

#[path = "../blizzard_help_frame_loads.rs"]
mod blizzard_help_frame_loads;

#[path = "../blizzard_house_editor_loads.rs"]
mod blizzard_house_editor_loads;

#[path = "../blizzard_house_list_loads.rs"]
mod blizzard_house_list_loads;

#[path = "../blizzard_housing_create_neighborhood_loads.rs"]
mod blizzard_housing_create_neighborhood_loads;

#[path = "../blizzard_housing_tutorials_loads.rs"]
mod blizzard_housing_tutorials_loads;

#[path = "../blizzard_landing_soulbinds_loads.rs"]
mod blizzard_landing_soulbinds_loads;

#[path = "../blizzard_mail_frame_loads.rs"]
mod blizzard_mail_frame_loads;

#[path = "../blizzard_minimap_hybrid_state.rs"]
mod blizzard_minimap_hybrid_state;

#[path = "../blizzard_obliterum_ui_loads.rs"]
mod blizzard_obliterum_ui_loads;

#[path = "../blizzard_print_handler_loads.rs"]
mod blizzard_print_handler_loads;

#[path = "../blizzard_raid_ui_loads.rs"]
mod blizzard_raid_ui_loads;

#[path = "../blizzard_report_frame_loads.rs"]
mod blizzard_report_frame_loads;

#[path = "../blizzard_restricted_addon_environment_loads.rs"]
mod blizzard_restricted_addon_environment_loads;

#[path = "../blizzard_shared.rs"]
mod blizzard_shared;

#[path = "../blizzard_spectate_frame_loads.rs"]
mod blizzard_spectate_frame_loads;

#[path = "../blizzard_static_popup_loads.rs"]
mod blizzard_static_popup_loads;

#[path = "../blizzard_store_ui_loads.rs"]
mod blizzard_store_ui_loads;

#[path = "../blizzard_subtitles_loads.rs"]
mod blizzard_subtitles_loads;

#[path = "../blizzard_tiered_entrance_traits_loads.rs"]
mod blizzard_tiered_entrance_traits_loads;

#[path = "../blizzard_tutorials_loads.rs"]
mod blizzard_tutorials_loads;

#[path = "../blizzard_ui_blizzard_async_request.rs"]
mod blizzard_ui_blizzard_async_request;

#[path = "../blizzard_ui_unit.rs"]
mod blizzard_ui_unit;

#[path = "../blizzard_ui_widgets_loads.rs"]
mod blizzard_ui_widgets_loads;

#[path = "../blizzard_zone_ability_loads.rs"]
mod blizzard_zone_ability_loads;

#[path = "../button_xml_atlas.rs"]
mod button_xml_atlas;

#[path = "../c12_disabled_check_consumer.rs"]
mod c12_disabled_check_consumer;

#[path = "../c_allied_races_globals.rs"]
mod c_allied_races_globals;

#[path = "../c_anima_diversion.rs"]
mod c_anima_diversion;

#[path = "../c_api_surface.rs"]
mod c_api_surface;

#[path = "../c_artifact_ui_globals.rs"]
mod c_artifact_ui_globals;

#[path = "../c_auction_house_probes.rs"]
mod c_auction_house_probes;

#[path = "../c_autocomplete.rs"]
mod c_autocomplete;

#[path = "../c_color_pvp_defaults_probes.rs"]
mod c_color_pvp_defaults_probes;

#[path = "../c_cooldown_viewer_probes.rs"]
mod c_cooldown_viewer_probes;

#[cfg(feature = "optional-tests")]
#[path = "../c_function_diff_coverage.rs"]
mod c_function_diff_coverage;

#[path = "../c_housing_favor_bar.rs"]
mod c_housing_favor_bar;

#[path = "../c_item_api.rs"]
mod c_item_api;

#[path = "../c_loot_journal_registration.rs"]
mod c_loot_journal_registration;

#[path = "../c_party_info_probes.rs"]
mod c_party_info_probes;

#[path = "../c_pet_bar_globals.rs"]
mod c_pet_bar_globals;

#[path = "../c_prof_specs_perks.rs"]
mod c_prof_specs_perks;

#[path = "../c_reincarnation_probes.rs"]
mod c_reincarnation_probes;

#[path = "../c_scenario_probes.rs"]
mod c_scenario_probes;

#[cfg(feature = "optional-tests")]
#[path = "../c_ui_color_globalcolor.rs"]
mod c_ui_color_globalcolor;

#[path = "../c_xp_honor_rest_globals.rs"]
mod c_xp_honor_rest_globals;

#[path = "../calendar_supplied_consumers.rs"]
mod calendar_supplied_consumers;

#[path = "../cf2_combat_aura_controls.rs"]
mod cf2_combat_aura_controls;

#[path = "../cf2_housing_plot.rs"]
mod cf2_housing_plot;

#[path = "../cf2_tts.rs"]
mod cf2_tts;

#[path = "../character_creation_modern_glue.rs"]
mod character_creation_modern_glue;

#[path = "../chat_display_channel_rows.rs"]
mod chat_display_channel_rows;

#[path = "../checkbutton_render_order.rs"]
mod checkbutton_render_order;

#[path = "../class_power.rs"]
mod class_power;

#[path = "../classic_action_status.rs"]
mod classic_action_status;

#[path = "../classic_auction_house.rs"]
mod classic_auction_house;

#[path = "../classic_client_gaps.rs"]
mod classic_client_gaps;

#[path = "../classic_expansion_at_most.rs"]
mod classic_expansion_at_most;

#[path = "../classic_item_catalog.rs"]
mod classic_item_catalog;

#[path = "../classic_panel_queries.rs"]
mod classic_panel_queries;

#[path = "../classic_texture_texcoord_validation.rs"]
mod classic_texture_texcoord_validation;

#[path = "../classic_wrath_backdrop_quads.rs"]
mod classic_wrath_backdrop_quads;

#[path = "../click_all_frames.rs"]
mod click_all_frames;

#[path = "../click_targeting.rs"]
mod click_targeting;

#[path = "../client_spell_records.rs"]
mod client_spell_records;

#[path = "../combat_rating_indices.rs"]
mod combat_rating_indices;

#[path = "../combat_text_stagger.rs"]
mod combat_text_stagger;

#[path = "../companion_functions.rs"]
mod companion_functions;

#[path = "../covenant_sanctum_ui.rs"]
mod covenant_sanctum_ui;

#[path = "../currency_transfer_arguments.rs"]
mod currency_transfer_arguments;

#[path = "../current_region.rs"]
mod current_region;

#[path = "../cursor_return.rs"]
mod cursor_return;

#[path = "../cursor_slot_compatibility_api.rs"]
mod cursor_slot_compatibility_api;

#[path = "../cvar_info.rs"]
mod cvar_info;

#[path = "../debug_api.rs"]
mod debug_api;

#[path = "../draw_order_flips.rs"]
mod draw_order_flips;

#[path = "../dropped_script_errors.rs"]
mod dropped_script_errors;

#[path = "../edit_mode_layout_sharing.rs"]
mod edit_mode_layout_sharing;

#[path = "../editbox_arrow_pressed.rs"]
mod editbox_arrow_pressed;

#[path = "../editbox_tick_boundary.rs"]
mod editbox_tick_boundary;

#[path = "../encounter_event_sound_no_error.rs"]
mod encounter_event_sound_no_error;

#[path = "../encounter_events.rs"]
mod encounter_events;

#[path = "../encounter_journal_regressions.rs"]
mod encounter_journal_regressions;

#[path = "../encounter_timeline_view.rs"]
mod encounter_timeline_view;

#[path = "../era_engraving.rs"]
mod era_engraving;

#[path = "../error_handler_plain_message.rs"]
mod error_handler_plain_message;

#[path = "../error_report_before_unwind.rs"]
mod error_report_before_unwind;

#[path = "../event_callback_lists.rs"]
mod event_callback_lists;

#[path = "../focus_frame_scale.rs"]
mod focus_frame_scale;

#[path = "../font_object_color.rs"]
mod font_object_color;

#[path = "../fontstring_empty_extent.rs"]
mod fontstring_empty_extent;

#[path = "../fontstring_text_scale.rs"]
mod fontstring_text_scale;

#[path = "../forever_api_gaps_26.rs"]
mod forever_api_gaps_26;

#[path = "../forever_audit3_consumers.rs"]
mod forever_audit3_consumers;

#[path = "../forever_audit6_consumers.rs"]
mod forever_audit6_consumers;

#[path = "../forever_bag_sort.rs"]
mod forever_bag_sort;

#[path = "../forever_chat_alert.rs"]
mod forever_chat_alert;

#[path = "../forever_dual_spec_switch.rs"]
mod forever_dual_spec_switch;

#[path = "../forever_fix_61.rs"]
mod forever_fix_61;

#[path = "../forever_gamepad_checkbox.rs"]
mod forever_gamepad_checkbox;

#[path = "../forever_legacy_rewards.rs"]
mod forever_legacy_rewards;

#[path = "../forever_low_rank_spells.rs"]
mod forever_low_rank_spells;

#[path = "../forever_spell_passive_consumer.rs"]
mod forever_spell_passive_consumer;

#[path = "../forever_stock_consumers.rs"]
mod forever_stock_consumers;

#[path = "../forever_transaction_consumers.rs"]
mod forever_transaction_consumers;

#[path = "../forever_ui64.rs"]
mod forever_ui64;

#[path = "../forever_visible_ui_55.rs"]
mod forever_visible_ui_55;

#[path = "../forever_visible_ui_9.rs"]
mod forever_visible_ui_9;

#[path = "../frame_edit_mode_methods.rs"]
mod frame_edit_mode_methods;

#[path = "../frame_field_environment.rs"]
mod frame_field_environment;

#[path = "../garrison_adventures.rs"]
mod garrison_adventures;

#[path = "../garrison_buildings.rs"]
mod garrison_buildings;

#[path = "../garrison_client_scope.rs"]
mod garrison_client_scope;

#[path = "../garrison_damage_classes.rs"]
mod garrison_damage_classes;

#[path = "../garrison_followers.rs"]
mod garrison_followers;

#[path = "../garrison_mission_tooltip.rs"]
mod garrison_mission_tooltip;

#[path = "../garrison_missions.rs"]
mod garrison_missions;

#[path = "../garrison_recruiter.rs"]
mod garrison_recruiter;

#[path = "../garrison_shipments.rs"]
mod garrison_shipments;

#[path = "../garrison_spell_targets.rs"]
mod garrison_spell_targets;

#[path = "../garrison_talent_reads.rs"]
mod garrison_talent_reads;

#[path = "../groupfinder_parent_keys.rs"]
mod groupfinder_parent_keys;

#[path = "../guid_is_player.rs"]
mod guid_is_player;

#[path = "../guild_bank_money_consumer.rs"]
mod guild_bank_money_consumer;

#[path = "../guild_leadership_requests.rs"]
mod guild_leadership_requests;

#[path = "../guild_logo.rs"]
mod guild_logo;

#[path = "../heartbeat_layout_geometry.rs"]
mod heartbeat_layout_geometry;

#[path = "../host_call_depth.rs"]
mod host_call_depth;

#[path = "../housing_category_search.rs"]
mod housing_category_search;

#[path = "../housing_decor.rs"]
mod housing_decor;

#[path = "../inline_icon_width.rs"]
mod inline_icon_width;

#[path = "../instance_info.rs"]
mod instance_info;

#[path = "../intl_date_formatting.rs"]
mod intl_date_formatting;

#[path = "../intrinsic_types.rs"]
mod intrinsic_types;

#[path = "../inventory_probes.rs"]
mod inventory_probes;

#[path = "../item_child_info_api.rs"]
mod item_child_info_api;

#[path = "../item_cooldowns.rs"]
mod item_cooldowns;

#[path = "../item_data_request.rs"]
mod item_data_request;

#[path = "../item_drop_on_unit_consumer.rs"]
mod item_drop_on_unit_consumer;

#[path = "../item_equip_by_name_api.rs"]
mod item_equip_by_name_api;

#[path = "../item_info_names.rs"]
mod item_info_names;

#[path = "../item_interaction_pending.rs"]
mod item_interaction_pending;

#[path = "../item_legacy_boundary.rs"]
mod item_legacy_boundary;

#[path = "../item_pickup_secure_drag_consumer.rs"]
mod item_pickup_secure_drag_consumer;

#[path = "../item_quality_colors.rs"]
mod item_quality_colors;

#[path = "../item_set_bonuses_supplied.rs"]
mod item_set_bonuses_supplied;

#[path = "../keep_models_82.rs"]
mod keep_models_82;

#[path = "../large_numbers.rs"]
mod large_numbers;

#[path = "../layout_cycle.rs"]
mod layout_cycle;

#[path = "../lfg_expand_search_prompt.rs"]
mod lfg_expand_search_prompt;

#[path = "../loss_of_control_model.rs"]
mod loss_of_control_model;

#[path = "../lua_extension_profile_gates.rs"]
mod lua_extension_profile_gates;

#[path = "../mainline_cast_times.rs"]
mod mainline_cast_times;

#[path = "../manual_sim_clock.rs"]
mod manual_sim_clock;

#[path = "../merchant_item_link.rs"]
mod merchant_item_link;

#[path = "../message_frame.rs"]
mod message_frame;

#[path = "../micro_menu.rs"]
mod micro_menu;

#[path = "../mists_addon_fixtures.rs"]
mod mists_addon_fixtures;

#[path = "../mists_currency_list.rs"]
mod mists_currency_list;

#[path = "../mists_dialog_helpers.rs"]
mod mists_dialog_helpers;

#[path = "../mists_forbidden_frames.rs"]
mod mists_forbidden_frames;

#[path = "../mists_hud_layout_regression.rs"]
mod mists_hud_layout_regression;

#[path = "../mists_interface_options_panel.rs"]
mod mists_interface_options_panel;

#[path = "../mists_map_display.rs"]
mod mists_map_display;

#[path = "../mists_micro_menu_icons.rs"]
mod mists_micro_menu_icons;

#[path = "../mists_nameplate_scale.rs"]
mod mists_nameplate_scale;

#[path = "../mists_reagent_quality_consumer.rs"]
mod mists_reagent_quality_consumer;

#[path = "../model_scene_view_insets.rs"]
mod model_scene_view_insets;

#[path = "../modern_retail_functions.rs"]
mod modern_retail_functions;

#[path = "../mouse_probes.rs"]
mod mouse_probes;

#[path = "../mouseover_leave_event.rs"]
mod mouseover_leave_event;

#[path = "../named_script_functions.rs"]
mod named_script_functions;

#[path = "../net_stats.rs"]
mod net_stats;

#[path = "../noop_hot_setters.rs"]
mod noop_hot_setters;

#[path = "../number_ids.rs"]
mod number_ids;

#[path = "../objective_tracker_bootstrap_boundaries.rs"]
mod objective_tracker_bootstrap_boundaries;

#[path = "../offer_verbs.rs"]
mod offer_verbs;

#[cfg(feature = "optional-tests")]
#[path = "../onupdate_handler_audit.rs"]
mod onupdate_handler_audit;

#[path = "../owned_item_events.rs"]
mod owned_item_events;

#[path = "../p1127_dye_colors.rs"]
mod p1127_dye_colors;

#[path = "../p1200_plain_globals.rs"]
mod p1200_plain_globals;

#[path = "../p1207_b16_colors.rs"]
mod p1207_b16_colors;

#[path = "../p1207_remaining_timeline_color_event.rs"]
mod p1207_remaining_timeline_color_event;

#[path = "../panel_harness_runtime.rs"]
mod panel_harness_runtime;

#[path = "../party_countdown.rs"]
mod party_countdown;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_2_cached_surfaces.rs"]
mod patch_10_0_2_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_2_publication_fixes.rs"]
mod patch_10_0_2_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_5_publication_sweep.rs"]
mod patch_10_1_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_7_publication_sweep.rs"]
mod patch_10_2_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_0_publication_fixes.rs"]
mod patch_11_1_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_5_publication_sweep.rs"]
mod patch_11_1_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_retirement.rs"]
mod patch_12_0_1_retirement;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_publication_sweep.rs"]
mod patch_12_0_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_access_restrictions.rs"]
mod patch_12_1_0_aura_access_restrictions;

#[path = "../patch_12_1_0_enums.rs"]
mod patch_12_1_0_enums;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_3_5_publication_sweep.rs"]
mod patch_3_3_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_3_4_publication_sweep.rs"]
mod patch_4_3_4_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_2_0_backing_behavior.rs"]
mod patch_5_2_0_backing_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_2_publication_sweep.rs"]
mod patch_5_4_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_5_0_publication_sweep.rs"]
mod patch_5_5_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_5_3_publication_sweep.rs"]
mod patch_5_5_3_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_2_5_publication_sweep.rs"]
mod patch_7_2_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_5_publication_sweep.rs"]
mod patch_8_1_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_5_toy_fanfare.rs"]
mod patch_8_1_5_toy_fanfare;

#[path = "../patch_8_3_0_classic_surfaces.rs"]
mod patch_8_3_0_classic_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_0_cached_surfaces.rs"]
mod patch_9_1_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_1_0_retirements.rs"]
mod patch_9_1_0_retirements;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_5_publication_sweep.rs"]
mod patch_9_2_5_publication_sweep;

#[path = "../pdeid_specialbar.rs"]
mod pdeid_specialbar;

#[path = "../pet_spec_infos.rs"]
mod pet_spec_infos;

#[path = "../ping_target_receiver.rs"]
mod ping_target_receiver;

#[path = "../ping_texture_kits.rs"]
mod ping_texture_kits;

#[path = "../pixel_rounding_probe.rs"]
mod pixel_rounding_probe;

#[path = "../prefork_full_ui_nested.rs"]
mod prefork_full_ui_nested;

#[path = "../protected_attribute_enforcement.rs"]
mod protected_attribute_enforcement;

#[path = "../ptr_forever_functions.rs"]
mod ptr_forever_functions;

#[path = "../ptr_functions.rs"]
mod ptr_functions;

#[path = "../ptr_gamepad_event_startup.rs"]
mod ptr_gamepad_event_startup;

#[path = "../ptr_global_strings.rs"]
mod ptr_global_strings;

#[cfg(feature = "optional-tests")]
#[path = "../ptr_i4_green1.rs"]
mod ptr_i4_green1;

#[path = "../ptr_published_queries.rs"]
mod ptr_published_queries;

#[path = "../ptr_quest_log_hover.rs"]
mod ptr_quest_log_hover;

#[path = "../ptr_quest_reward_currencies.rs"]
mod ptr_quest_reward_currencies;

#[path = "../ptr_regional_names.rs"]
mod ptr_regional_names;

#[path = "../ptr_rewards_shop.rs"]
mod ptr_rewards_shop;

#[path = "../ptr_spell_search.rs"]
mod ptr_spell_search;

#[path = "../ptr_stock_consumers.rs"]
mod ptr_stock_consumers;

#[path = "../ptr_tooltip_residue.rs"]
mod ptr_tooltip_residue;

#[path = "../ptr_transmog_valid_sets.rs"]
mod ptr_transmog_valid_sets;

#[path = "../pvp_request_consumers.rs"]
mod pvp_request_consumers;

#[path = "../quest_verbs.rs"]
mod quest_verbs;

#[path = "../r88e5_world_service_consumers.rs"]
mod r88e5_world_service_consumers;

#[path = "../raid_roster_unknown_name.rs"]
mod raid_roster_unknown_name;

#[path = "../raised_value.rs"]
mod raised_value;

#[path = "../recent_allies_supported_consumer.rs"]
mod recent_allies_supported_consumer;

#[path = "../rect_geometry.rs"]
mod rect_geometry;

#[path = "../region_alpha_validation.rs"]
mod region_alpha_validation;

#[path = "../render_order_world_map.rs"]
mod render_order_world_map;

#[path = "../reputation_admin_input.rs"]
mod reputation_admin_input;

#[path = "../retail_ellesmere_core_gamepad_consumer.rs"]
mod retail_ellesmere_core_gamepad_consumer;

#[path = "../retail_transmog_enabled.rs"]
mod retail_transmog_enabled;

#[path = "../retail_ui_audit10.rs"]
mod retail_ui_audit10;

#[path = "../retail_visible_ui_14.rs"]
mod retail_visible_ui_14;

#[path = "../retail_visible_ui_42.rs"]
mod retail_visible_ui_42;

#[path = "../rilua_admin_split_smoke.rs"]
mod rilua_admin_split_smoke;

#[path = "../runeforge_close_interaction.rs"]
mod runeforge_close_interaction;

#[path = "../runeforge_crafting.rs"]
mod runeforge_crafting;

#[path = "../screen_mode.rs"]
mod screen_mode;

#[path = "../script_support.rs"]
mod script_support;

#[path = "../scroll_range_update_pass.rs"]
mod scroll_range_update_pass;

#[path = "../secret_aura_spell_rejection.rs"]
mod secret_aura_spell_rejection;

#[path = "../secret_spell_presentation.rs"]
mod secret_spell_presentation;

#[path = "../secure_capsule.rs"]
mod secure_capsule;

#[path = "../secure_hook_forbidden.rs"]
mod secure_hook_forbidden;

#[path = "../secure_types_owner_preservation.rs"]
mod secure_types_owner_preservation;

#[path = "../securecall_rust_names.rs"]
mod securecall_rust_names;

#[path = "../self_cast.rs"]
mod self_cast;

#[path = "../set_font_addon_file.rs"]
mod set_font_addon_file;

#[path = "../shared_capability_queries.rs"]
mod shared_capability_queries;

#[path = "../sidepanel_atlas_refresh.rs"]
mod sidepanel_atlas_refresh;

#[path = "../sim_commands_achievement_debug.rs"]
mod sim_commands_achievement_debug;

#[path = "../slot_texture_names.rs"]
mod slot_texture_names;

#[path = "../social_queue_model.rs"]
mod social_queue_model;

#[path = "../social_ui_policy.rs"]
mod social_ui_policy;

#[path = "../spell_book_loss_of_control_outputs.rs"]
mod spell_book_loss_of_control_outputs;

#[path = "../spell_count_outputs.rs"]
mod spell_count_outputs;

#[path = "../spell_recovery.rs"]
mod spell_recovery;

#[path = "../spell_text_markers.rs"]
mod spell_text_markers;

#[path = "../spellbook.rs"]
mod spellbook;

#[path = "../startup_special_frames.rs"]
mod startup_special_frames;

#[path = "../storage_env_precedence.rs"]
mod storage_env_precedence;

#[path = "../store_secure_catalog.rs"]
mod store_secure_catalog;

#[path = "../stub_c_startup_token_tracker.rs"]
mod stub_c_startup_token_tracker;

#[path = "../stub_j_store_escape.rs"]
mod stub_j_store_escape;

#[path = "../stub_o_navigation.rs"]
mod stub_o_navigation;

#[path = "../stub_o_ui_ownership.rs"]
mod stub_o_ui_ownership;

#[path = "../c_item_api/support.rs"]
pub(crate) mod support;

#[path = "../table_util.rs"]
mod table_util;

#[path = "../target_spell_item_context.rs"]
mod target_spell_item_context;

#[path = "../targeting_cursor.rs"]
mod targeting_cursor;

#[path = "../taxi_legacy_routes.rs"]
mod taxi_legacy_routes;

#[path = "../template_child_anchor_override.rs"]
mod template_child_anchor_override;

#[path = "../test_crafting.rs"]
mod test_crafting;

#[path = "../test_keybindings_panels.rs"]
mod test_keybindings_panels;

#[path = "../test_keybindings_world_map_events.rs"]
mod test_keybindings_world_map_events;

#[path = "../text_base_color.rs"]
mod text_base_color;

#[path = "../text_layer_order.rs"]
mod text_layer_order;

#[path = "../texture_filter_modes.rs"]
mod texture_filter_modes;

#[path = "../tooltip_added_row_font.rs"]
mod tooltip_added_row_font;

#[path = "../tooltip_comparison_selection.rs"]
mod tooltip_comparison_selection;

#[path = "../tooltip_currency.rs"]
mod tooltip_currency;

#[path = "../tooltip_currency_r84.rs"]
mod tooltip_currency_r84;

#[path = "../tooltip_draw_order.rs"]
mod tooltip_draw_order;

#[path = "../tooltip_icon_row_width.rs"]
mod tooltip_icon_row_width;

#[path = "../tooltip_item_key.rs"]
mod tooltip_item_key;

#[path = "../tooltip_item_sources.rs"]
mod tooltip_item_sources;

#[path = "../tooltip_lfg_rewards.rs"]
mod tooltip_lfg_rewards;

#[path = "../tooltip_lifecycle_lane.rs"]
mod tooltip_lifecycle_lane;

#[path = "../tooltip_loot_roll.rs"]
mod tooltip_loot_roll;

#[path = "../tooltip_r7_slotted_keystone_info.rs"]
mod tooltip_r7_slotted_keystone_info;

#[path = "../tooltip_row_source.rs"]
mod tooltip_row_source;

#[path = "../tooltip_serializer_consumer_output.rs"]
mod tooltip_serializer_consumer_output;

#[path = "../tooltip_setter_show.rs"]
mod tooltip_setter_show;

#[path = "../tooltip_stock_rows.rs"]
mod tooltip_stock_rows;

#[path = "../tooltip_template_textures.rs"]
mod tooltip_template_textures;

#[path = "../tooltip_unit_buff_security.rs"]
mod tooltip_unit_buff_security;

#[path = "../tooltip_wrap_width_lane.rs"]
mod tooltip_wrap_width_lane;

#[path = "../tooltip_wrath_wide_title.rs"]
mod tooltip_wrath_wide_title;

#[path = "../torghast_probes.rs"]
mod torghast_probes;

#[path = "../trainer_service_tooltip.rs"]
mod trainer_service_tooltip;

#[path = "../transmog_outfit_info.rs"]
mod transmog_outfit_info;

#[path = "../transmog_outfit_lifecycle.rs"]
mod transmog_outfit_lifecycle;

#[path = "../transmog_outfit_slots.rs"]
mod transmog_outfit_slots;

#[path = "../ui_file_assets.rs"]
mod ui_file_assets;

#[path = "../ui_fix_77.rs"]
mod ui_fix_77;

#[path = "../ui_fix_84_item_use.rs"]
mod ui_fix_84_item_use;

#[path = "../ui_widget_fill_up_frames.rs"]
mod ui_widget_fill_up_frames;

#[path = "../ui_widget_horizontal_currencies_passive.rs"]
mod ui_widget_horizontal_currencies_passive;

#[path = "../ui_widget_manager_bars.rs"]
mod ui_widget_manager_bars;

#[path = "../ui_widget_manager_bullet_text_list.rs"]
mod ui_widget_manager_bullet_text_list;

#[path = "../ui_widget_unit_power_bar.rs"]
mod ui_widget_unit_power_bar;

#[path = "../utility_pools.rs"]
mod utility_pools;

#[path = "../visible_ui_17_emotes.rs"]
mod visible_ui_17_emotes;

#[path = "../visible_ui_17_targeting.rs"]
mod visible_ui_17_targeting;

#[path = "../voice_speak_for_me_active_input.rs"]
mod voice_speak_for_me_active_input;

#[path = "../widget_class_queries.rs"]
mod widget_class_queries;

#[path = "../widget_methods.rs"]
mod widget_methods;

#[path = "../widgets_b6_c5.rs"]
mod widgets_b6_c5;

#[path = "../widgets_b6_u3.rs"]
mod widgets_b6_u3;

#[path = "../world_map_voice_button_order.rs"]
mod world_map_voice_button_order;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_aura_xml.rs"]
mod wowforever_aura_xml;

#[path = "../wowforever_class_ids.rs"]
mod wowforever_class_ids;

#[path = "../wowforever_math.rs"]
mod wowforever_math;

#[path = "../wowforever_unit_interactions.rs"]
mod wowforever_unit_interactions;

#[path = "../wowless_generated_cvars.rs"]
mod wowless_generated_cvars;

#[path = "../wowless_luaobjects.rs"]
mod wowless_luaobjects;

#[path = "../wrath_achievement_tracking.rs"]
mod wrath_achievement_tracking;

#[path = "../wrath_casting_aura_contracts.rs"]
mod wrath_casting_aura_contracts;

#[path = "../wrath_macro_commands.rs"]
mod wrath_macro_commands;

#[path = "../wrath_party_roster.rs"]
mod wrath_party_roster;

#[path = "../wrath_quest_alpha_gradient.rs"]
mod wrath_quest_alpha_gradient;

#[path = "../wrath_unmasked_calendar.rs"]
mod wrath_unmasked_calendar;

#[path = "../wrath_vendor_cvars.rs"]
mod wrath_vendor_cvars;

#[path = "../xml_color_elements.rs"]
mod xml_color_elements;

#[path = "../xml_duplicate_frame_identity.rs"]
mod xml_duplicate_frame_identity;

#[path = "../xml_parsing_widgets.rs"]
mod xml_parsing_widgets;

#[path = "../xml_render_groups.rs"]
mod xml_render_groups;

#[path = "../xml_self_relative_key.rs"]
mod xml_self_relative_key;

#[path = "../xml_templates.rs"]
mod xml_templates;

#[path = "../xpcall_handler.rs"]
mod xpcall_handler;

#[path = "../zone_story_consumer.rs"]
mod zone_story_consumer;
