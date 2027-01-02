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

#[path = "../account_guid.rs"]
mod account_guid;

#[path = "../account_store.rs"]
mod account_store;

#[path = "../action_bar_spell_type_restriction.rs"]
mod action_bar_spell_type_restriction;

#[path = "../action_count_outputs.rs"]
mod action_count_outputs;

#[path = "../action_loss_control_cooldown_info.rs"]
mod action_loss_control_cooldown_info;

#[path = "../addon_coverage.rs"]
mod addon_coverage;

#[path = "../addon_list_scroll.rs"]
mod addon_list_scroll;

#[path = "../addons_beta_policy_consumers.rs"]
mod addons_beta_policy_consumers;

#[path = "../admin_spell_effects_api.rs"]
mod admin_spell_effects_api;

#[path = "../admin_zone_api.rs"]
mod admin_zone_api;

#[path = "../ambiguate_context.rs"]
mod ambiguate_context;

#[path = "../api_gaps38_pvp_availability.rs"]
mod api_gaps38_pvp_availability;

#[path = "../api_gaps_46_consumers.rs"]
mod api_gaps_46_consumers;

#[path = "../api_gaps_88_consumers.rs"]
mod api_gaps_88_consumers;

#[path = "../arena_host_inputs.rs"]
mod arena_host_inputs;

#[path = "../aura_api.rs"]
mod aura_api;

#[path = "../aura_secret_display.rs"]
mod aura_secret_display;

#[path = "../aura_util_surface.rs"]
mod aura_util_surface;

#[path = "../battle_net_menu_consumer.rs"]
mod battle_net_menu_consumer;

#[path = "../binding_context_creature_id_gates.rs"]
mod binding_context_creature_id_gates;

#[path = "../blizzard_auction_house_item_search.rs"]
mod blizzard_auction_house_item_search;

#[path = "../blizzard_auction_house_load.rs"]
mod blizzard_auction_house_load;

#[path = "../blizzard_auction_house_subframes.rs"]
mod blizzard_auction_house_subframes;

#[path = "../blizzard_auth_challenge_ui_secure_env.rs"]
mod blizzard_auth_challenge_ui_secure_env;

#[path = "../blizzard_auto_complete_button_click.rs"]
mod blizzard_auto_complete_button_click;

#[path = "../blizzard_auto_complete_button_click_custom.rs"]
mod blizzard_auto_complete_button_click_custom;

#[path = "../blizzard_auto_complete_button_height_lockdown.rs"]
mod blizzard_auto_complete_button_height_lockdown;

#[path = "../blizzard_auto_complete_load.rs"]
mod blizzard_auto_complete_load;

#[path = "../blizzard_auto_complete_onload.rs"]
mod blizzard_auto_complete_onload;

#[path = "../blizzard_auto_complete_popup_list_cycle.rs"]
mod blizzard_auto_complete_popup_list_cycle;

#[path = "../blizzard_auto_complete_popup_list_result_mixin.rs"]
mod blizzard_auto_complete_popup_list_result_mixin;

#[path = "../blizzard_auto_complete_popup_list_row_init.rs"]
mod blizzard_auto_complete_popup_list_row_init;

#[path = "../blizzard_azerite_essence_ui_can_activate_in_combat.rs"]
mod blizzard_azerite_essence_ui_can_activate_in_combat;

#[path = "../blizzard_azerite_essence_ui_locked_minor_slot_atlases.rs"]
mod blizzard_azerite_essence_ui_locked_minor_slot_atlases;

#[path = "../blizzard_azerite_respec_ui_azerite_respec_item_dispatches_popup.rs"]
mod blizzard_azerite_respec_ui_azerite_respec_item_dispatches_popup;

#[path = "../blizzard_azerite_respec_ui_help_tip_dismisses_on_drop.rs"]
mod blizzard_azerite_respec_ui_help_tip_dismisses_on_drop;

#[path = "../blizzard_azerite_respec_ui_help_tip_shows_first_open.rs"]
mod blizzard_azerite_respec_ui_help_tip_shows_first_open;

#[path = "../blizzard_azerite_respec_ui_item_slot_right_click_clears.rs"]
mod blizzard_azerite_respec_ui_item_slot_right_click_clears;

#[path = "../blizzard_buff_frame_loads.rs"]
mod blizzard_buff_frame_loads;

#[path = "../blizzard_catalog_shop_top_up_flow_loads.rs"]
mod blizzard_catalog_shop_top_up_flow_loads;

#[path = "../blizzard_console_loads.rs"]
mod blizzard_console_loads;

#[path = "../blizzard_debug_tools_callback.rs"]
mod blizzard_debug_tools_callback;

#[path = "../blizzard_delves_toast_loads.rs"]
mod blizzard_delves_toast_loads;

#[path = "../blizzard_deprecated_auto_complete_loads.rs"]
mod blizzard_deprecated_auto_complete_loads;

#[path = "../blizzard_deprecated_chat_info_loads.rs"]
mod blizzard_deprecated_chat_info_loads;

#[path = "../blizzard_deprecated_housing_catalog_loads.rs"]
mod blizzard_deprecated_housing_catalog_loads;

#[path = "../blizzard_deprecated_unit_script_loads.rs"]
mod blizzard_deprecated_unit_script_loads;

#[path = "../blizzard_dispatcher_loads.rs"]
mod blizzard_dispatcher_loads;

#[path = "../blizzard_edit_mode_loads.rs"]
mod blizzard_edit_mode_loads;

#[path = "../blizzard_expansion_trial_loads.rs"]
mod blizzard_expansion_trial_loads;

#[path = "../blizzard_flyout_loads.rs"]
mod blizzard_flyout_loads;

#[path = "../blizzard_foundation_lane.rs"]
mod blizzard_foundation_lane;

#[path = "../blizzard_glue_parent_loads.rs"]
mod blizzard_glue_parent_loads;

#[path = "../blizzard_housing_charter_loads.rs"]
mod blizzard_housing_charter_loads;

#[path = "../blizzard_housing_model_preview_loads.rs"]
mod blizzard_housing_model_preview_loads;

#[path = "../blizzard_housing_templates_loads.rs"]
mod blizzard_housing_templates_loads;

#[path = "../blizzard_item_belt_frame_loads.rs"]
mod blizzard_item_belt_frame_loads;

#[path = "../blizzard_main_menu_bar_bag_buttons_loads.rs"]
mod blizzard_main_menu_bar_bag_buttons_loads;

#[path = "../blizzard_menu_loads.rs"]
mod blizzard_menu_loads;

#[path = "../blizzard_minimap_loads.rs"]
mod blizzard_minimap_loads;

#[path = "../blizzard_performance_bar_loads.rs"]
mod blizzard_performance_bar_loads;

#[path = "../blizzard_perks_program_loads.rs"]
mod blizzard_perks_program_loads;

#[path = "../blizzard_player_choice_loads.rs"]
mod blizzard_player_choice_loads;

#[path = "../blizzard_player_spells_loads.rs"]
mod blizzard_player_spells_loads;

#[path = "../blizzard_plunderstorm_basics_loads.rs"]
mod blizzard_plunderstorm_basics_loads;

#[path = "../blizzard_professions_book_loads.rs"]
mod blizzard_professions_book_loads;

#[path = "../blizzard_progression_lane.rs"]
mod blizzard_progression_lane;

#[path = "../blizzard_pvp_match_loads.rs"]
mod blizzard_pvp_match_loads;

#[path = "../blizzard_remix_artifact_ui_loads.rs"]
mod blizzard_remix_artifact_ui_loads;

#[path = "../blizzard_runeforge_ui_loads.rs"]
mod blizzard_runeforge_ui_loads;

#[path = "../blizzard_shared_map_data_providers_loads.rs"]
mod blizzard_shared_map_data_providers_loads;

#[path = "../blizzard_shared_xml_base_loads.rs"]
mod blizzard_shared_xml_base_loads;

#[path = "../blizzard_simple_checkout_loads.rs"]
mod blizzard_simple_checkout_loads;

#[path = "../blizzard_transform_tree_loads.rs"]
mod blizzard_transform_tree_loads;

#[path = "../blizzard_transmog_shared_loads.rs"]
mod blizzard_transmog_shared_loads;

#[path = "../blizzard_ui_blizzard_actionbar.rs"]
mod blizzard_ui_blizzard_actionbar;

#[path = "../blizzard_ui_blizzard_addonperformance.rs"]
mod blizzard_ui_blizzard_addonperformance;

#[path = "../blizzard_ui_blizzard_arrow_callout_frame.rs"]
mod blizzard_ui_blizzard_arrow_callout_frame;

#[path = "../c_adventure_map.rs"]
mod c_adventure_map;

#[path = "../c_auction_house_item_search.rs"]
mod c_auction_house_item_search;

#[path = "../c_gossip_info_probes.rs"]
mod c_gossip_info_probes;

#[path = "../c_lfg_info_probes.rs"]
mod c_lfg_info_probes;

#[path = "../c_map_battleground_compat.rs"]
mod c_map_battleground_compat;

#[path = "../c_paper_doll_info.rs"]
mod c_paper_doll_info;

#[path = "../c_player_interaction_manager_globals.rs"]
mod c_player_interaction_manager_globals;

#[path = "../c_tracking_defaults_probes.rs"]
mod c_tracking_defaults_probes;

#[path = "../c_transmog_outfit_info_locks.rs"]
mod c_transmog_outfit_info_locks;

#[path = "../c_ui.rs"]
mod c_ui;

#[path = "../c_unit_auras_admin.rs"]
mod c_unit_auras_admin;

#[path = "../c_wow_token_public.rs"]
mod c_wow_token_public;

#[path = "../calculate_string_edit_distance.rs"]
mod calculate_string_edit_distance;

#[path = "../casc_loading.rs"]
mod casc_loading;

#[path = "../cast_bar_id.rs"]
mod cast_bar_id;

#[path = "../cf2_executable_busy_retry.rs"]
mod cf2_executable_busy_retry;

#[path = "../channel_lifecycle.rs"]
mod channel_lifecycle;

#[path = "../channel_verbs.rs"]
mod channel_verbs;

#[path = "../character_create_altered_form.rs"]
mod character_create_altered_form;

#[path = "../classic_battle_net_friends.rs"]
mod classic_battle_net_friends;

#[path = "../classic_calendar_panel.rs"]
mod classic_calendar_panel;

#[path = "../classic_club_calls.rs"]
mod classic_club_calls;

#[path = "../classic_combatlog_startup.rs"]
mod classic_combatlog_startup;

#[path = "../classic_difficulty.rs"]
mod classic_difficulty;

#[path = "../classic_friend_selection.rs"]
mod classic_friend_selection;

#[path = "../classic_guild_bank.rs"]
mod classic_guild_bank;

#[path = "../classic_luaobjects_heal_prediction.rs"]
mod classic_luaobjects_heal_prediction;

#[path = "../classic_quest_auto_complete.rs"]
mod classic_quest_auto_complete;

#[path = "../classic_secure_item_equip.rs"]
mod classic_secure_item_equip;

#[path = "../click_binding_spell_identifier.rs"]
mod click_binding_spell_identifier;

#[path = "../club_finder_disable_reason.rs"]
mod club_finder_disable_reason;

#[path = "../combat_audio_spec_setting_enum.rs"]
mod combat_audio_spec_setting_enum;

#[path = "../commentator_api.rs"]
mod commentator_api;

#[path = "../compact_raid_manager_visibility.rs"]
mod compact_raid_manager_visibility;

#[path = "../container_cleanup_preferences.rs"]
mod container_cleanup_preferences;

#[path = "../container_legacy_boundary.rs"]
mod container_legacy_boundary;

#[path = "../container_split_use.rs"]
mod container_split_use;

#[path = "../cooldown_restriction.rs"]
mod cooldown_restriction;

#[path = "../cooldown_widget.rs"]
mod cooldown_widget;

#[path = "../corpse_map_position.rs"]
mod corpse_map_position;

#[path = "../cursor_model_consumers.rs"]
mod cursor_model_consumers;

#[path = "../curve_point_order.rs"]
mod curve_point_order;

#[path = "../datamine_xml_lifecycle.rs"]
mod datamine_xml_lifecycle;

#[path = "../death_recap_has_events.rs"]
mod death_recap_has_events;

#[path = "../difficulty_info.rs"]
mod difficulty_info;

#[path = "../dropdown_cached_provider.rs"]
mod dropdown_cached_provider;

#[path = "../edit_mode_bootstrap_boundaries.rs"]
mod edit_mode_bootstrap_boundaries;

#[path = "../editbox_input_render_text.rs"]
mod editbox_input_render_text;

#[path = "../editbox_stub_family.rs"]
mod editbox_stub_family;

#[cfg(feature = "optional-tests")]
#[path = "../enum_diff_coverage.rs"]
mod enum_diff_coverage;

#[path = "../equipment_set_carried_items.rs"]
mod equipment_set_carried_items;

#[path = "../error_handler_semantics.rs"]
mod error_handler_semantics;

#[path = "../fast_handler_late_bind.rs"]
mod fast_handler_late_bind;

#[path = "../follower_nameplate_display.rs"]
mod follower_nameplate_display;

#[path = "../font_api.rs"]
mod font_api;

#[path = "../fontstring_alpha_gradient.rs"]
mod fontstring_alpha_gradient;

#[path = "../fontstring_natural_width.rs"]
mod fontstring_natural_width;

#[path = "../forever_character_remaining_stats.rs"]
mod forever_character_remaining_stats;

#[path = "../forever_currency_transfer.rs"]
mod forever_currency_transfer;

#[path = "../forever_fix_63.rs"]
mod forever_fix_63;

#[path = "../forever_fix_64.rs"]
mod forever_fix_64;

#[path = "../forever_glue_display_defaults.rs"]
mod forever_glue_display_defaults;

#[path = "../forever_glue_events_and_names.rs"]
mod forever_glue_events_and_names;

#[path = "../forever_lfg_vanilla_style_apis.rs"]
mod forever_lfg_vanilla_style_apis;

#[path = "../forever_merchant_buyback_cursor.rs"]
mod forever_merchant_buyback_cursor;

#[path = "../forever_panel_state.rs"]
mod forever_panel_state;

#[path = "../forever_profession_quality_consumer.rs"]
mod forever_profession_quality_consumer;

#[path = "../forever_secure_publication.rs"]
mod forever_secure_publication;

#[path = "../forever_startup_services.rs"]
mod forever_startup_services;

#[path = "../forever_temporary_enchantment.rs"]
mod forever_temporary_enchantment;

#[path = "../forever_trainer_talent_wipe.rs"]
mod forever_trainer_talent_wipe;

#[path = "../forever_visible_ui_52.rs"]
mod forever_visible_ui_52;

#[path = "../frame_level_helpers.rs"]
mod frame_level_helpers;

#[path = "../friend_list_ignore_consumer.rs"]
mod friend_list_ignore_consumer;

#[path = "../future_spells.rs"]
mod future_spells;

#[path = "../garrison_combat_ally.rs"]
mod garrison_combat_ally;

#[path = "../gc_pacing.rs"]
mod gc_pacing;

#[path = "../glue_audio.rs"]
mod glue_audio;

#[path = "../glue_login_automatic_boost.rs"]
mod glue_login_automatic_boost;

#[path = "../glue_login_chat_policy.rs"]
mod glue_login_chat_policy;

#[path = "../glue_video_capabilities.rs"]
mod glue_video_capabilities;

#[path = "../guild_control.rs"]
mod guild_control;

#[path = "../guild_info_probes.rs"]
mod guild_info_probes;

#[path = "../guild_throttle_consumers.rs"]
mod guild_throttle_consumers;

#[path = "../hit_test_targeting.rs"]
mod hit_test_targeting;

#[path = "../house_exterior.rs"]
mod house_exterior;

#[path = "../indented_word_wrap.rs"]
mod indented_word_wrap;

#[path = "../inert_global_offsets_retire_97.rs"]
mod inert_global_offsets_retire_97;

#[path = "../inventory_slot_info.rs"]
mod inventory_slot_info;

#[path = "../item_button_bootstrap_boundaries.rs"]
mod item_button_bootstrap_boundaries;

#[path = "../item_count.rs"]
mod item_count;

#[path = "../item_family_api.rs"]
mod item_family_api;

#[path = "../item_global_profiles.rs"]
mod item_global_profiles;

#[path = "../item_reward_type_worldmap_consumer.rs"]
mod item_reward_type_worldmap_consumer;

#[path = "../item_spec_info_merchant_consumer.rs"]
mod item_spec_info_merchant_consumer;

#[path = "../item_stats_client.rs"]
mod item_stats_client;

#[path = "../item_stats_supplied.rs"]
mod item_stats_supplied;

#[path = "../keep_models_80.rs"]
mod keep_models_80;

#[path = "../keep_models_85.rs"]
mod keep_models_85;

#[path = "../keybindings.rs"]
mod keybindings;

#[path = "../keyboard.rs"]
mod keyboard;

#[path = "../locked_rilua_identity.rs"]
mod locked_rilua_identity;

#[path = "../major_faction_renown_level.rs"]
mod major_faction_renown_level;

#[path = "../merchant_junk_count.rs"]
mod merchant_junk_count;

#[path = "../merchant_purchases.rs"]
mod merchant_purchases;

#[path = "../message_verbs.rs"]
mod message_verbs;

#[path = "../methods_anchor.rs"]
mod methods_anchor;

#[path = "../misc_frame_provider_preservation.rs"]
mod misc_frame_provider_preservation;

#[path = "../mists_applied_item_transmog.rs"]
mod mists_applied_item_transmog;

#[path = "../mists_global_strings.rs"]
mod mists_global_strings;

#[path = "../mists_mail_panel.rs"]
mod mists_mail_panel;

#[path = "../mists_panel_interaction_audit.rs"]
mod mists_panel_interaction_audit;

#[path = "../mists_panel_parity_runner.rs"]
mod mists_panel_parity_runner;

#[path = "../mists_r88ai.rs"]
mod mists_r88ai;

#[path = "../mists_social_panels.rs"]
mod mists_social_panels;

#[path = "../mists_utility_dialog_interactions.rs"]
mod mists_utility_dialog_interactions;

#[path = "../mount_spell_identifier.rs"]
mod mount_spell_identifier;

#[path = "../native_defaults_modern.rs"]
mod native_defaults_modern;

#[path = "../navigation_target_consumer.rs"]
mod navigation_target_consumer;

#[path = "../nine_slice.rs"]
mod nine_slice;

#[path = "../onupdate_error_reporting.rs"]
mod onupdate_error_reporting;

#[path = "../p1200_mixed.rs"]
mod p1200_mixed;

#[path = "../p1207_gap_closures.rs"]
mod p1207_gap_closures;

#[path = "../p1207_mythic_calendar.rs"]
mod p1207_mythic_calendar;

#[path = "../panel_toggle_verbs.rs"]
mod panel_toggle_verbs;

#[cfg(feature = "optional-tests")]
#[path = "../party_1207_audit.rs"]
mod party_1207_audit;

#[path = "../party_ai_membership.rs"]
mod party_ai_membership;

#[path = "../party_info_loot.rs"]
mod party_info_loot;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_5_publication_sweep.rs"]
mod patch_10_0_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_0_cached_surfaces.rs"]
mod patch_10_2_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_0_publication_fixes.rs"]
mod patch_10_2_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_5_secure_cvars.rs"]
mod patch_10_2_5_secure_cvars;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_0_publication_sweep.rs"]
mod patch_11_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_publication_sweep.rs"]
mod patch_12_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_social.rs"]
mod patch_12_0_1_social;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_b01_b04.rs"]
mod patch_12_0_7_b01_b04;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_b23_b28.rs"]
mod patch_12_0_7_b23_b28;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_added_globals.rs"]
mod patch_12_1_0_added_globals;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_creation.rs"]
mod patch_12_1_0_aura_creation;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_aura_sounds.rs"]
mod patch_12_1_0_aura_sounds;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_framexml_migrations.rs"]
mod patch_12_1_0_framexml_migrations;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_unit_secrecy.rs"]
mod patch_12_1_0_unit_secrecy;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_7_toc.rs"]
mod patch_12_1_7_toc;

#[path = "../patch_3_1_0_publication_sweep.rs"]
mod patch_3_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_3_0_motion_xml.rs"]
mod patch_3_3_0_motion_xml;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_3_0_publication_sweep.rs"]
mod patch_4_3_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_3_4_session_clock.rs"]
mod patch_4_3_4_session_clock;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_2_0_publication_sweep.rs"]
mod patch_5_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_3_0_behavior.rs"]
mod patch_5_3_0_behavior;

#[path = "../patch_5_4_1_behavior.rs"]
mod patch_5_4_1_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_8_combat_restrictions.rs"]
mod patch_5_4_8_combat_restrictions;

#[path = "../patch_7_2_0_behavior.rs"]
mod patch_7_2_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_3_0_publication_sweep.rs"]
mod patch_7_3_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_3_0_sound_model.rs"]
mod patch_7_3_0_sound_model;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_3_2_publication_sweep.rs"]
mod patch_7_3_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_0_cached_surfaces.rs"]
mod patch_8_1_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_0_publication_fixes.rs"]
mod patch_8_1_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_3_7_publication_sweep.rs"]
mod patch_8_3_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_5_cached_surfaces.rs"]
mod patch_9_0_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_5_publication_fixes.rs"]
mod patch_9_0_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_2_0_publication_sweep.rs"]
mod patch_9_2_0_publication_sweep;

#[path = "../perks_activities_original_tracker.rs"]
mod perks_activities_original_tracker;

#[path = "../photo_sharing.rs"]
mod photo_sharing;

#[path = "../player_currency_category.rs"]
mod player_currency_category;

#[path = "../pointer_focus_hidden.rs"]
mod pointer_focus_hidden;

#[path = "../private_warning_text_anchor.rs"]
mod private_warning_text_anchor;

#[path = "../prof_specs_reminders.rs"]
mod prof_specs_reminders;

#[path = "../ptr_gamepad_hover_startup.rs"]
mod ptr_gamepad_hover_startup;

#[path = "../ptr_item_level_color.rs"]
mod ptr_item_level_color;

#[path = "../ptr_smart_navigation.rs"]
mod ptr_smart_navigation;

#[path = "../ptr_user_defaults.rs"]
mod ptr_user_defaults;

#[path = "../ptr_weapon_enchant_consumer.rs"]
mod ptr_weapon_enchant_consumer;

#[path = "../pvp_probes.rs"]
mod pvp_probes;

#[path = "../quest_counts.rs"]
mod quest_counts;

#[path = "../reincarnation.rs"]
mod reincarnation;

#[path = "../reload_state.rs"]
mod reload_state;

#[path = "../repro_tooltip_width.rs"]
mod repro_tooltip_width;

#[path = "../reputation_host_consumer.rs"]
mod reputation_host_consumer;

#[path = "../restricted_outfit_index.rs"]
mod restricted_outfit_index;

#[path = "../retail_send_addon_message.rs"]
mod retail_send_addon_message;

#[path = "../retail_unit_queries.rs"]
mod retail_unit_queries;

#[path = "../retail_visible_ui_13.rs"]
mod retail_visible_ui_13;

#[path = "../retail_visible_ui_5.rs"]
mod retail_visible_ui_5;

#[path = "../retail_visible_ui_57.rs"]
mod retail_visible_ui_57;

#[path = "../retail_visible_ui_8.rs"]
mod retail_visible_ui_8;

#[path = "../saved_instance_tuple.rs"]
mod saved_instance_tuple;

#[path = "../screenshot_ui_scale_layout.rs"]
mod screenshot_ui_scale_layout;

#[path = "../script_taint_source.rs"]
mod script_taint_source;

#[path = "../secret_aura_field_publication.rs"]
mod secret_aura_field_publication;

#[path = "../secret_selector_aura_caster.rs"]
mod secret_selector_aura_caster;

#[path = "../secret_selector_classification.rs"]
mod secret_selector_classification;

#[path = "../secret_selector_counts.rs"]
mod secret_selector_counts;

#[path = "../secret_spell_link.rs"]
mod secret_spell_link;

#[path = "../secure_transfer.rs"]
mod secure_transfer;

#[path = "../server_snapshot_server_state.rs"]
mod server_snapshot_server_state;

#[path = "../social_probes.rs"]
mod social_probes;

#[path = "../spacing_roundtrip.rs"]
mod spacing_roundtrip;

#[path = "../spell_book_flyouts.rs"]
mod spell_book_flyouts;

#[path = "../spell_flyout_legacy_boundary.rs"]
mod spell_flyout_legacy_boundary;

#[path = "../spellbook_r88m4_consumer_items.rs"]
mod spellbook_r88m4_consumer_items;

#[path = "../spellbook_r88m4_legacy.rs"]
mod spellbook_r88m4_legacy;

#[path = "../store_api.rs"]
mod store_api;

#[path = "../store_currency_region.rs"]
mod store_currency_region;

#[path = "../store_frame.rs"]
mod store_frame;

#[path = "../talent_change_events.rs"]
mod talent_change_events;

#[path = "../template_layer_inheritance.rs"]
mod template_layer_inheritance;

#[path = "../tertiary_stat_inputs.rs"]
mod tertiary_stat_inputs;

#[path = "../test_c_map_user_waypoint.rs"]
mod test_c_map_user_waypoint;

#[path = "../texture_draw_layer_validation.rs"]
mod texture_draw_layer_validation;

#[path = "../texture_source_cache.rs"]
mod texture_source_cache;

#[path = "../timerunning.rs"]
mod timerunning;

#[path = "../tooltip_artifact_power.rs"]
mod tooltip_artifact_power;

#[path = "../tooltip_comparison_model.rs"]
mod tooltip_comparison_model;

#[path = "../tooltip_d56_serialization.rs"]
mod tooltip_d56_serialization;

#[path = "../tooltip_enhanced_conduit.rs"]
mod tooltip_enhanced_conduit;

#[path = "../tooltip_forever322_consumers.rs"]
mod tooltip_forever322_consumers;

#[path = "../tooltip_forever_four_getters.rs"]
mod tooltip_forever_four_getters;

#[path = "../tooltip_legacy_getter_audit.rs"]
mod tooltip_legacy_getter_audit;

#[path = "../tooltip_lifecycle_owner_lane.rs"]
mod tooltip_lifecycle_owner_lane;

#[path = "../tooltip_owner_anchors.rs"]
mod tooltip_owner_anchors;

#[path = "../tooltip_r7_selected.rs"]
mod tooltip_r7_selected;

#[path = "../tooltip_totem_forever.rs"]
mod tooltip_totem_forever;

#[path = "../transmog_outfit_situation_catalog.rs"]
mod transmog_outfit_situation_catalog;

#[path = "../tutorial_api.rs"]
mod tutorial_api;

#[path = "../ui_fix_66.rs"]
mod ui_fix_66;

#[path = "../ui_fix_74.rs"]
mod ui_fix_74;

#[path = "../ui_widget_capture_zone.rs"]
mod ui_widget_capture_zone;

#[path = "../ui_widget_icon_text_and_currencies.rs"]
mod ui_widget_icon_text_and_currencies;

#[path = "../ui_widget_text_column_ptr.rs"]
mod ui_widget_text_column_ptr;

#[path = "../ui_widget_texture_and_text_row.rs"]
mod ui_widget_texture_and_text_row;

#[path = "../ui_widget_texture_animation.rs"]
mod ui_widget_texture_animation;

#[path = "../ui_widget_visualization_feed.rs"]
mod ui_widget_visualization_feed;

#[path = "../unit_api.rs"]
mod unit_api;

#[path = "../unit_aura_blocked_clear.rs"]
mod unit_aura_blocked_clear;

#[path = "../unit_aura_filter_query.rs"]
mod unit_aura_filter_query;

#[path = "../unit_is_player.rs"]
mod unit_is_player;

#[path = "../unit_liveness_probes.rs"]
mod unit_liveness_probes;

#[path = "../unit_popup_difficulty_host_inputs.rs"]
mod unit_popup_difficulty_host_inputs;

#[path = "../unit_power_bar_catalog.rs"]
mod unit_power_bar_catalog;

#[path = "../unit_presentation_inputs.rs"]
mod unit_presentation_inputs;

#[path = "../vanilla_trade_skill_api.rs"]
mod vanilla_trade_skill_api;

#[path = "../vehicle_seat_indicator_consumer.rs"]
mod vehicle_seat_indicator_consumer;

#[path = "../vignette_snapshot.rs"]
mod vignette_snapshot;

#[path = "../voice_login_consumer.rs"]
mod voice_login_consumer;

#[path = "../widgets_b6_c4.rs"]
mod widgets_b6_c4;

#[path = "../wowforever_battle_net_account_consumer.rs"]
mod wowforever_battle_net_account_consumer;

#[path = "../wowforever_character_name_constants.rs"]
mod wowforever_character_name_constants;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_cooldown_categories.rs"]
mod wowforever_cooldown_categories;

#[path = "../wowforever_finite_constants.rs"]
mod wowforever_finite_constants;

#[path = "../wowforever_inventory_slots.rs"]
mod wowforever_inventory_slots;

#[path = "../wowforever_raid_marker_constants.rs"]
mod wowforever_raid_marker_constants;

#[path = "../wowforever_rolesets.rs"]
mod wowforever_rolesets;

#[path = "../wowless_generated_namespace_metadata.rs"]
mod wowless_generated_namespace_metadata;

#[path = "../wowless_generated_profile_surface.rs"]
mod wowless_generated_profile_surface;

#[path = "../wowless_kiosk.rs"]
mod wowless_kiosk;

#[path = "../wowless_namespaces.rs"]
mod wowless_namespaces;

#[path = "../wowless_sync.rs"]
mod wowless_sync;

#[path = "../wrath_action_contract.rs"]
mod wrath_action_contract;

#[path = "../wrath_admin_mailbox_events.rs"]
mod wrath_admin_mailbox_events;

#[path = "../wrath_character_pane.rs"]
mod wrath_character_pane;

#[path = "../wrath_currency_tokenui.rs"]
mod wrath_currency_tokenui;

#[path = "../wrath_event_cursor_flush.rs"]
mod wrath_event_cursor_flush;

#[path = "../wrath_host_lists.rs"]
mod wrath_host_lists;

#[cfg(feature = "optional-tests")]
#[path = "../wrath_legacy_lod_retail_preservation.rs"]
mod wrath_legacy_lod_retail_preservation;

#[path = "../wrath_option_toggles.rs"]
mod wrath_option_toggles;

#[path = "../wrath_quest_accept.rs"]
mod wrath_quest_accept;

#[path = "../wrath_quest_objectives.rs"]
mod wrath_quest_objectives;

#[path = "../wrath_quest_watch_manual.rs"]
mod wrath_quest_watch_manual;

#[path = "../wrath_s49_companion.rs"]
mod wrath_s49_companion;

#[path = "../wrath_script_globals.rs"]
mod wrath_script_globals;

#[path = "../wrath_social_frame.rs"]
mod wrath_social_frame;

#[path = "../xml_native_colors.rs"]
mod xml_native_colors;
