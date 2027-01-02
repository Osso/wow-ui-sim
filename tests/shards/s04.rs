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

#[path = "../abbreviate_numbers_globals.rs"]
mod abbreviate_numbers_globals;

#[path = "../account_preferred_play.rs"]
mod account_preferred_play;

#[path = "../achievement_eligible_api.rs"]
mod achievement_eligible_api;

#[path = "../action_macro_tooltip.rs"]
mod action_macro_tooltip;

#[path = "../action_range_check.rs"]
mod action_range_check;

#[path = "../action_swap.rs"]
mod action_swap;

#[path = "../action_usability_modern_supplied.rs"]
mod action_usability_modern_supplied;

#[path = "../addon_message_prefixes.rs"]
mod addon_message_prefixes;

#[path = "../addon_profiler_measured_call.rs"]
mod addon_profiler_measured_call;

#[path = "../admin_buff_api.rs"]
mod admin_buff_api;

#[path = "../admin_event_api.rs"]
mod admin_event_api;

#[path = "../animation_set_parent.rs"]
mod animation_set_parent;

#[path = "../api_gaps_32_game_mode.rs"]
mod api_gaps_32_game_mode;

#[path = "../api_gaps_49_scoreboard.rs"]
mod api_gaps_49_scoreboard;

#[path = "../api_gaps_82_consumers.rs"]
mod api_gaps_82_consumers;

#[path = "../api_shape_equipment_set.rs"]
mod api_shape_equipment_set;

#[path = "../archaeology_active_artifact.rs"]
mod archaeology_active_artifact;

#[path = "../aura_refresh_duration.rs"]
mod aura_refresh_duration;

#[path = "../bag_placement.rs"]
mod bag_placement;

#[path = "../battle_net_api.rs"]
mod battle_net_api;

#[path = "../binding_xml_dispatch.rs"]
mod binding_xml_dispatch;

#[path = "../bit_library.rs"]
mod bit_library;

#[path = "../black_market_namespace.rs"]
mod black_market_namespace;

#[path = "../blizzard_auction_house_commodity_search.rs"]
mod blizzard_auction_house_commodity_search;

#[path = "../blizzard_auction_house_dependencies.rs"]
mod blizzard_auction_house_dependencies;

#[path = "../blizzard_auction_house_mixin_methods.rs"]
mod blizzard_auction_house_mixin_methods;

#[path = "../blizzard_auth_challenge_ui_input_count.rs"]
mod blizzard_auth_challenge_ui_input_count;

#[path = "../blizzard_auth_challenge_ui_load.rs"]
mod blizzard_auth_challenge_ui_load;

#[path = "../blizzard_auth_challenge_ui_lockdown.rs"]
mod blizzard_auth_challenge_ui_lockdown;

#[path = "../blizzard_auth_challenge_ui_surface.rs"]
mod blizzard_auth_challenge_ui_surface;

#[path = "../blizzard_auto_complete_hide_attached.rs"]
mod blizzard_auto_complete_hide_attached;

#[path = "../blizzard_auto_complete_popup_list_mixin.rs"]
mod blizzard_auto_complete_popup_list_mixin;

#[path = "../blizzard_auto_complete_popup_list_resize.rs"]
mod blizzard_auto_complete_popup_list_resize;

#[path = "../blizzard_auto_complete_popup_list_show_resets_scroll.rs"]
mod blizzard_auto_complete_popup_list_show_resets_scroll;

#[path = "../blizzard_azerite_essence_ui_activate_essence.rs"]
mod blizzard_azerite_essence_ui_activate_essence;

#[path = "../blizzard_azerite_essence_ui_essence_hyperlink.rs"]
mod blizzard_azerite_essence_ui_essence_hyperlink;

#[path = "../blizzard_azerite_essence_ui_forge_lifecycle.rs"]
mod blizzard_azerite_essence_ui_forge_lifecycle;

#[path = "../blizzard_azerite_essence_ui_no_lua_errors.rs"]
mod blizzard_azerite_essence_ui_no_lua_errors;

#[path = "../blizzard_azerite_essence_ui_on_mouse_up_clears_pending.rs"]
mod blizzard_azerite_essence_ui_on_mouse_up_clears_pending;

#[path = "../blizzard_azerite_essence_ui_uipanel_registration.rs"]
mod blizzard_azerite_essence_ui_uipanel_registration;

#[path = "../blizzard_azerite_respec_ui_global_strings.rs"]
mod blizzard_azerite_respec_ui_global_strings;

#[path = "../blizzard_calendar_loads.rs"]
mod blizzard_calendar_loads;

#[path = "../blizzard_chromie_time_ui_loads.rs"]
mod blizzard_chromie_time_ui_loads;

#[path = "../blizzard_combat_audio_alerts_loads.rs"]
mod blizzard_combat_audio_alerts_loads;

#[path = "../blizzard_communities_secure_loads.rs"]
mod blizzard_communities_secure_loads;

#[path = "../blizzard_deprecated_spell_script_loads.rs"]
mod blizzard_deprecated_spell_script_loads;

#[path = "../blizzard_encounter_timeline_loads.rs"]
mod blizzard_encounter_timeline_loads;

#[path = "../blizzard_environment_cleanup_loads.rs"]
mod blizzard_environment_cleanup_loads;

#[path = "../blizzard_frame_stack_loads.rs"]
mod blizzard_frame_stack_loads;

#[path = "../blizzard_frame_xml_base_loads.rs"]
mod blizzard_frame_xml_base_loads;

#[path = "../blizzard_global_fx_model_scenes_loads.rs"]
mod blizzard_global_fx_model_scenes_loads;

#[path = "../blizzard_glue_xml_loads.rs"]
mod blizzard_glue_xml_loads;

#[path = "../blizzard_gm_chat_ui_loads.rs"]
mod blizzard_gm_chat_ui_loads;

#[path = "../blizzard_islands_queue_ui_loads.rs"]
mod blizzard_islands_queue_ui_loads;

#[path = "../blizzard_load_locale_loads.rs"]
mod blizzard_load_locale_loads;

#[path = "../blizzard_major_factions_loads.rs"]
mod blizzard_major_factions_loads;

#[path = "../blizzard_map_canvas_loads.rs"]
mod blizzard_map_canvas_loads;

#[path = "../blizzard_match_celebration_party_pose_ui_loads.rs"]
mod blizzard_match_celebration_party_pose_ui_loads;

#[path = "../blizzard_minimap_tracking.rs"]
mod blizzard_minimap_tracking;

#[path = "../blizzard_nameplates_loads.rs"]
mod blizzard_nameplates_loads;

#[path = "../blizzard_notification_loads.rs"]
mod blizzard_notification_loads;

#[path = "../blizzard_plunderstorm_prematch_ui_loads.rs"]
mod blizzard_plunderstorm_prematch_ui_loads;

#[path = "../blizzard_poi_button_loads.rs"]
mod blizzard_poi_button_loads;

#[path = "../blizzard_ptr_feedback_loads.rs"]
mod blizzard_ptr_feedback_loads;

#[path = "../blizzard_queue_status_frame_loads.rs"]
mod blizzard_queue_status_frame_loads;

#[path = "../blizzard_reforging_ui_loads.rs"]
mod blizzard_reforging_ui_loads;

#[path = "../blizzard_script_errors_loads.rs"]
mod blizzard_script_errors_loads;

#[path = "../blizzard_token_ui_loads.rs"]
mod blizzard_token_ui_loads;

#[path = "../blizzard_tutorial_manager_loads.rs"]
mod blizzard_tutorial_manager_loads;

#[path = "../blizzard_ui_blizzard_apidocumentation_generated.rs"]
mod blizzard_ui_blizzard_apidocumentation_generated;

#[path = "../blizzard_ui_parent_panel_manager_loads.rs"]
mod blizzard_ui_parent_panel_manager_loads;

#[path = "../blizzard_unit_popup_loads.rs"]
mod blizzard_unit_popup_loads;

#[path = "../blizzard_world_loot_object_list_loads.rs"]
mod blizzard_world_loot_object_list_loads;

#[path = "../c_action_bar_state_globals.rs"]
mod c_action_bar_state_globals;

#[path = "../c_ardenweald_gardening.rs"]
mod c_ardenweald_gardening;

#[path = "../c_artifact_ui_panel.rs"]
mod c_artifact_ui_panel;

#[path = "../c_barber_shop.rs"]
mod c_barber_shop;

#[path = "../c_collection_api.rs"]
mod c_collection_api;

#[path = "../c_death_recap_probes.rs"]
mod c_death_recap_probes;

#[path = "../c_factory_m3_social.rs"]
mod c_factory_m3_social;

#[path = "../c_loot_journal_item_sets.rs"]
mod c_loot_journal_item_sets;

#[path = "../c_major_faction_display_defaults_probes.rs"]
mod c_major_faction_display_defaults_probes;

#[path = "../c_major_factions_globals.rs"]
mod c_major_factions_globals;

#[path = "../c_map_api.rs"]
mod c_map_api;

#[path = "../c_map_groups.rs"]
mod c_map_groups;

#[path = "../c_nameplate_probes.rs"]
mod c_nameplate_probes;

#[path = "../c_navigation_probes.rs"]
mod c_navigation_probes;

#[path = "../c_quest_offer.rs"]
mod c_quest_offer;

#[path = "../c_spell_probes.rs"]
mod c_spell_probes;

#[path = "../c_voice_chat_probes.rs"]
mod c_voice_chat_probes;

#[path = "../carried_bag_range.rs"]
mod carried_bag_range;

#[path = "../cf2_combat_filter_preservation.rs"]
mod cf2_combat_filter_preservation;

#[path = "../cf2_group_map_icons.rs"]
mod cf2_group_map_icons;

#[path = "../cfactory_t6_opaque.rs"]
mod cfactory_t6_opaque;

#[path = "../challenge_power_level_damage_health_mods.rs"]
mod challenge_power_level_damage_health_mods;

#[path = "../character_create_bootstrap_boundaries.rs"]
mod character_create_bootstrap_boundaries;

#[path = "../character_creation_random_names.rs"]
mod character_creation_random_names;

#[path = "../character_name_validation.rs"]
mod character_name_validation;

#[path = "../character_stats.rs"]
mod character_stats;

#[path = "../chat_init.rs"]
mod chat_init;

#[path = "../checkbutton_checked_input.rs"]
mod checkbutton_checked_input;

#[path = "../classic_chat_dock.rs"]
mod classic_chat_dock;

#[path = "../classic_class_trainer.rs"]
mod classic_class_trainer;

#[path = "../classic_collections_producers.rs"]
mod classic_collections_producers;

#[path = "../classic_cursor_slot.rs"]
mod classic_cursor_slot;

#[path = "../classic_guild_event_log.rs"]
mod classic_guild_event_log;

#[path = "../classic_inspect_panel.rs"]
mod classic_inspect_panel;

#[path = "../classic_item_socketing_panel.rs"]
mod classic_item_socketing_panel;

#[path = "../classic_macro_tooltips.rs"]
mod classic_macro_tooltips;

#[path = "../classic_nameplate_manager.rs"]
mod classic_nameplate_manager;

#[path = "../classic_pet_constants.rs"]
mod classic_pet_constants;

#[path = "../classic_player_actions.rs"]
mod classic_player_actions;

#[path = "../classic_wrath_backdrop.rs"]
mod classic_wrath_backdrop;

#[path = "../client_context_queries.rs"]
mod client_context_queries;

#[path = "../club_membership.rs"]
mod club_membership;

#[path = "../cmd_option_form_conditions.rs"]
mod cmd_option_form_conditions;

#[path = "../colour_markup.rs"]
mod colour_markup;

#[path = "../combat_audio_manager_consumer.rs"]
mod combat_audio_manager_consumer;

#[path = "../combat_log_refilter.rs"]
mod combat_log_refilter;

#[path = "../combat_probes.rs"]
mod combat_probes;

#[path = "../combo_points.rs"]
mod combo_points;

#[path = "../commentator_spectating.rs"]
mod commentator_spectating;

#[path = "../compat_overrides.rs"]
mod compat_overrides;

#[path = "../console_presentation_consumer.rs"]
mod console_presentation_consumer;

#[path = "../copy_to_clipboard.rs"]
mod copy_to_clipboard;

#[path = "../cvar_bitfields.rs"]
mod cvar_bitfields;

#[path = "../death_release_dialog.rs"]
mod death_release_dialog;

#[path = "../debug_locals.rs"]
mod debug_locals;

#[path = "../discord_forever_publication.rs"]
mod discord_forever_publication;

#[path = "../documented_globals.rs"]
mod documented_globals;

#[path = "../editbox_text_defaults.rs"]
mod editbox_text_defaults;

#[path = "../empty_profession_bag_filter_consumer.rs"]
mod empty_profession_bag_filter_consumer;

#[path = "../encoding_util_binary.rs"]
mod encoding_util_binary;

#[path = "../encounter_timeline_forever.rs"]
mod encounter_timeline_forever;

#[path = "../encounter_warning_preview.rs"]
mod encounter_warning_preview;

#[path = "../enumerate_frames.rs"]
mod enumerate_frames;

#[path = "../event_delivery.rs"]
mod event_delivery;

#[path = "../event_gc_rooting.rs"]
mod event_gc_rooting;

#[path = "../fastrandom.rs"]
mod fastrandom;

#[path = "../file_id_from_path.rs"]
mod file_id_from_path;

#[path = "../fontstring_text_limits.rs"]
mod fontstring_text_limits;

#[path = "../forever_api_gaps_28.rs"]
mod forever_api_gaps_28;

#[path = "../forever_aura_carryover.rs"]
mod forever_aura_carryover;

#[path = "../forever_character_stat_contributions.rs"]
mod forever_character_stat_contributions;

#[path = "../forever_fix_62.rs"]
mod forever_fix_62;

#[path = "../forever_glue_text_scale.rs"]
mod forever_glue_text_scale;

#[path = "../forever_ptr_feedback_startup.rs"]
mod forever_ptr_feedback_startup;

#[path = "../forever_restricted_execution.rs"]
mod forever_restricted_execution;

#[path = "../forever_scenario_bonus.rs"]
mod forever_scenario_bonus;

#[path = "../forever_startup_gaps.rs"]
mod forever_startup_gaps;

#[path = "../forever_supplied_queries.rs"]
mod forever_supplied_queries;

#[path = "../forever_visible_ui_15.rs"]
mod forever_visible_ui_15;

#[path = "../forever_visible_ui_42.rs"]
mod forever_visible_ui_42;

#[path = "../forever_visible_ui_53.rs"]
mod forever_visible_ui_53;

#[path = "../forever_visible_ui_56.rs"]
mod forever_visible_ui_56;

#[path = "../form_bar_page.rs"]
mod form_bar_page;

#[path = "../form_buffs.rs"]
mod form_buffs;

#[path = "../form_page_seed.rs"]
mod form_page_seed;

#[path = "../frame_field_taint_full_ui.rs"]
mod frame_field_taint_full_ui;

#[path = "../frame_unregister_unknown.rs"]
mod frame_unregister_unknown;

#[path = "../game_menu.rs"]
mod game_menu;

#[path = "../gamepad_buttons.rs"]
mod gamepad_buttons;

#[path = "../get_color_for_currency_reward.rs"]
mod get_color_for_currency_reward;

#[path = "../glue_store.rs"]
mod glue_store;

#[path = "../gossip_probes.rs"]
mod gossip_probes;

#[path = "../group_role_counts.rs"]
mod group_role_counts;

#[path = "../group_verbs.rs"]
mod group_verbs;

#[path = "../guild_info.rs"]
mod guild_info;

#[path = "../handle_aware_parity.rs"]
mod handle_aware_parity;

#[path = "../hero_talents_render.rs"]
mod hero_talents_render;

#[path = "../house_editor_forever.rs"]
mod house_editor_forever;

#[path = "../house_exterior_core_fixture.rs"]
mod house_exterior_core_fixture;

#[path = "../housing.rs"]
mod housing;

#[path = "../housing_bundle_structures.rs"]
mod housing_bundle_structures;

#[path = "../housing_catalog_base_lookups.rs"]
mod housing_catalog_base_lookups;

#[path = "../housing_dashboard.rs"]
mod housing_dashboard;

#[path = "../housing_inspect_mode.rs"]
mod housing_inspect_mode;

#[path = "../housing_pending_decor.rs"]
mod housing_pending_decor;

#[path = "../housing_storage_entry_updated.rs"]
mod housing_storage_entry_updated;

#[path = "../illusion_category_queries.rs"]
mod illusion_category_queries;

#[path = "../instanced_identity.rs"]
mod instanced_identity;

#[path = "../intl_number_formatting.rs"]
mod intl_number_formatting;

#[path = "../item_effect_lines.rs"]
mod item_effect_lines;

#[path = "../item_set_info_boss_consumer.rs"]
mod item_set_info_boss_consumer;

#[path = "../item_use.rs"]
mod item_use;

#[path = "../keep_models_79.rs"]
mod keep_models_79;

#[path = "../key_recipients.rs"]
mod key_recipients;

#[path = "../known_and_book_spells.rs"]
mod known_and_book_spells;

#[path = "../layout_resolve.rs"]
mod layout_resolve;

#[path = "../legacy_sound_driver_catalog.rs"]
mod legacy_sound_driver_catalog;

#[path = "../level_link_original_spellbook.rs"]
mod level_link_original_spellbook;

#[path = "../lfd_specific_dungeons.rs"]
mod lfd_specific_dungeons;

#[path = "../lfg_categories.rs"]
mod lfg_categories;

#[path = "../lfg_queue_consumers.rs"]
mod lfg_queue_consumers;

#[path = "../lfg_role_check.rs"]
mod lfg_role_check;

#[path = "../live_fallback_catalog_state.rs"]
mod live_fallback_catalog_state;

#[path = "../loader_specimens_f13.rs"]
mod loader_specimens_f13;

#[path = "../macro_icon_consumers.rs"]
mod macro_icon_consumers;

#[path = "../macro_window_icons.rs"]
mod macro_window_icons;

#[path = "../mail_refund_dialog.rs"]
mod mail_refund_dialog;

#[path = "../mail_verbs.rs"]
mod mail_verbs;

#[path = "../make_modifiers.rs"]
mod make_modifiers;

#[path = "../map_scalar_secret_inputs.rs"]
mod map_scalar_secret_inputs;

#[path = "../menu_helper_bootstrap_boundaries.rs"]
mod menu_helper_bootstrap_boundaries;

#[path = "../merchant_cursor.rs"]
mod merchant_cursor;

#[path = "../methods_button_textures.rs"]
mod methods_button_textures;

#[path = "../mists_battlefield_map_panel.rs"]
mod mists_battlefield_map_panel;

#[path = "../mists_class_colors.rs"]
mod mists_class_colors;

#[path = "../mists_collections_panel.rs"]
mod mists_collections_panel;

#[path = "../mists_corpse_position.rs"]
mod mists_corpse_position;

#[path = "../mists_encounter_journal_panel.rs"]
mod mists_encounter_journal_panel;

#[path = "../mists_inspect_guild_control_interactions.rs"]
mod mists_inspect_guild_control_interactions;

#[path = "../mists_item_upgrade.rs"]
mod mists_item_upgrade;

#[path = "../mists_loot_panel.rs"]
mod mists_loot_panel;

#[path = "../mists_r21_reputation.rs"]
mod mists_r21_reputation;

#[path = "../mists_r88ah.rs"]
mod mists_r88ah;

#[path = "../mists_r88aj.rs"]
mod mists_r88aj;

#[path = "../mists_reforging.rs"]
mod mists_reforging;

#[path = "../model_scene_clear_scene.rs"]
mod model_scene_clear_scene;

#[path = "../model_scene_get_actor_by_tag.rs"]
mod model_scene_get_actor_by_tag;

#[path = "../modern_bank_close.rs"]
mod modern_bank_close;

#[path = "../mount_from_item.rs"]
mod mount_from_item;

#[path = "../mount_summon.rs"]
mod mount_summon;

#[path = "../mouse_tm_commands.rs"]
mod mouse_tm_commands;

#[path = "../mouseover_unit.rs"]
mod mouseover_unit;

#[path = "../movie_start.rs"]
mod movie_start;

#[path = "../movie_subtitles.rs"]
mod movie_subtitles;

#[path = "../multi_cast_totems.rs"]
mod multi_cast_totems;

#[path = "../native_housing_names.rs"]
mod native_housing_names;

#[path = "../native_name_gate.rs"]
mod native_name_gate;

#[path = "../neighborhood_initiative.rs"]
mod neighborhood_initiative;

#[path = "../nil_symbol_access.rs"]
mod nil_symbol_access;

#[path = "../number_argument_errors.rs"]
mod number_argument_errors;

#[path = "../on_update_modes.rs"]
mod on_update_modes;

#[path = "../p1127_house_editor.rs"]
mod p1127_house_editor;

#[path = "../p1127_housing_queries.rs"]
mod p1127_housing_queries;

#[path = "../p1200_unit_identity.rs"]
mod p1200_unit_identity;

#[path = "../p1207_merchant_currencies.rs"]
mod p1207_merchant_currencies;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_7_cached_surfaces.rs"]
mod patch_10_2_7_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_7_publication_fixes.rs"]
mod patch_10_2_7_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_0_cached_surfaces.rs"]
mod patch_11_0_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_0_publication_fixes.rs"]
mod patch_11_0_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_0_publication_sweep.rs"]
mod patch_11_0_0_publication_sweep;

#[path = "../patch_11_0_5_cached_surfaces.rs"]
mod patch_11_0_5_cached_surfaces;

#[path = "../patch_11_0_7_cached_raid_targets.rs"]
mod patch_11_0_7_cached_raid_targets;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_5_publication_fixes.rs"]
mod patch_11_1_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_1_7_publication_sweep.rs"]
mod patch_11_1_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_1207_b39_b44.rs"]
mod patch_1207_b39_b44;

#[path = "../patch_12_0_0_deprecated.rs"]
mod patch_12_0_0_deprecated;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_cooldown.rs"]
mod patch_12_0_1_cooldown;

#[path = "../patch_12_0_1_enums.rs"]
mod patch_12_0_1_enums;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_policy.rs"]
mod patch_12_0_1_policy;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_secure_delegate.rs"]
mod patch_12_0_1_secure_delegate;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_enum_additions.rs"]
mod patch_12_0_5_enum_additions;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_pending_mouse.rs"]
mod patch_12_0_5_pending_mouse;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_sweep_globals.rs"]
mod patch_12_0_5_sweep_globals;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_managed_aura_buttons.rs"]
mod patch_12_1_0_managed_aura_buttons;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_managed_aura_enchants.rs"]
mod patch_12_1_0_managed_aura_enchants;

#[cfg(feature = "optional-tests")]
#[path = "../patch_2_4_2_factory.rs"]
mod patch_2_4_2_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_0_3_factory.rs"]
mod patch_3_0_3_factory;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_3_3_publication_sweep.rs"]
mod patch_3_3_3_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_2_0_behavior.rs"]
mod patch_4_2_0_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_4_1_publication_sweep.rs"]
mod patch_5_4_1_publication_sweep;

#[path = "../patch_5_4_2_behavior.rs"]
mod patch_5_4_2_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_5_5_2_publication_sweep.rs"]
mod patch_5_5_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_0_3_behavior.rs"]
mod patch_7_0_3_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_1_0_publication_sweep.rs"]
mod patch_7_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_0_publication_sweep.rs"]
mod patch_8_1_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_5_cached_surfaces.rs"]
mod patch_8_1_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_1_5_publication_fixes.rs"]
mod patch_8_1_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_5_publication_sweep.rs"]
mod patch_8_2_5_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_1_cached_surfaces.rs"]
mod patch_9_0_1_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_1_publication_fixes.rs"]
mod patch_9_0_1_publication_fixes;

#[path = "../perks_program_supplied_consumers.rs"]
mod perks_program_supplied_consumers;

#[path = "../pet_battle_action_legality.rs"]
mod pet_battle_action_legality;

#[path = "../pet_hover_api.rs"]
mod pet_hover_api;

#[path = "../pet_hover_state.rs"]
mod pet_hover_state;

#[path = "../pet_info.rs"]
mod pet_info;

#[path = "../ping_secure_sends.rs"]
mod ping_secure_sends;

#[path = "../private_aura_sound_removal.rs"]
mod private_aura_sound_removal;

#[path = "../professions_spellbook.rs"]
mod professions_spellbook;

#[path = "../ptr1217_user_defaults.rs"]
mod ptr1217_user_defaults;

#[path = "../ptr_tooltip_combat_range.rs"]
mod ptr_tooltip_combat_range;

#[cfg(feature = "optional-tests")]
#[path = "../publication_sweep_client_lines.rs"]
mod publication_sweep_client_lines;

#[path = "../pvp_lifetime_stats.rs"]
mod pvp_lifetime_stats;

#[path = "../quest_log_quest_type.rs"]
mod quest_log_quest_type;

#[path = "../recent_runtime_bootstrap_boundaries.rs"]
mod recent_runtime_bootstrap_boundaries;

#[path = "../render_order.rs"]
mod render_order;

#[path = "../retail_data_derived_preservation.rs"]
mod retail_data_derived_preservation;

#[path = "../retail_visible_ui_12.rs"]
mod retail_visible_ui_12;

#[path = "../retail_visible_ui_consumers.rs"]
mod retail_visible_ui_consumers;

#[path = "../root_region_order.rs"]
mod root_region_order;

#[path = "../runtime_bootstrap_boundaries.rs"]
mod runtime_bootstrap_boundaries;

#[path = "../scenario_model.rs"]
mod scenario_model;

#[path = "../scenario_unit_criteria.rs"]
mod scenario_unit_criteria;

#[path = "../script_object_context_access.rs"]
mod script_object_context_access;

#[path = "../scroll_widgets.rs"]
mod scroll_widgets;

#[path = "../seconds_formatter_format.rs"]
mod seconds_formatter_format;

#[path = "../secret_spell_tooltip.rs"]
mod secret_spell_tooltip;

#[path = "../secret_text_aspect_consumer.rs"]
mod secret_text_aspect_consumer;

#[path = "../secure_group_headers.rs"]
mod secure_group_headers;

#[path = "../securecall_aura_source.rs"]
mod securecall_aura_source;

#[path = "../set_cvar_global.rs"]
mod set_cvar_global;

#[path = "../settings_retire_workarounds_94.rs"]
mod settings_retire_workarounds_94;

#[path = "../shapeshift_forms.rs"]
mod shapeshift_forms;

#[path = "../small_client_globals.rs"]
mod small_client_globals;

#[path = "../social_settings.rs"]
mod social_settings;

#[path = "../specialization_legacy_boundary.rs"]
mod specialization_legacy_boundary;

#[path = "../spell_auto_place.rs"]
mod spell_auto_place;

#[path = "../spell_base_retail_security.rs"]
mod spell_base_retail_security;

#[path = "../spell_book_banks.rs"]
mod spell_book_banks;

#[path = "../spell_class.rs"]
mod spell_class;

#[path = "../spell_cost_range_rows.rs"]
mod spell_cost_range_rows;

#[path = "../spell_identifier_resolver.rs"]
mod spell_identifier_resolver;

#[path = "../spell_native_verified.rs"]
mod spell_native_verified;

#[path = "../spell_overrides.rs"]
mod spell_overrides;

#[path = "../spellbook_autocast_consumer.rs"]
mod spellbook_autocast_consumer;

#[path = "../spellbook_go_to_spell.rs"]
mod spellbook_go_to_spell;

#[path = "../spellbook_layout.rs"]
mod spellbook_layout;

#[path = "../spellbook_r88m4_find.rs"]
mod spellbook_r88m4_find;

#[path = "../spellbook_r88m4_items.rs"]
mod spellbook_r88m4_items;

#[path = "../store_shop_queries.rs"]
mod store_shop_queries;

#[path = "../store_tree.rs"]
mod store_tree;

#[path = "../stub_e_actionbar_events.rs"]
mod stub_e_actionbar_events;

#[path = "../stub_j_character_title.rs"]
mod stub_j_character_title;

#[path = "../template_existence.rs"]
mod template_existence;

#[path = "../template_on_load_errors.rs"]
mod template_on_load_errors;

#[path = "../test_addon_disable_blocks_load.rs"]
mod test_addon_disable_blocks_load;

#[path = "../test_keybindings_spellbook_talents.rs"]
mod test_keybindings_spellbook_talents;

#[path = "../test_showuipanel_professions_crafting.rs"]
mod test_showuipanel_professions_crafting;

#[path = "../texture_file_dimensions.rs"]
mod texture_file_dimensions;

#[path = "../texture_xml_wrap_modes.rs"]
mod texture_xml_wrap_modes;

#[path = "../time_and_run_binding.rs"]
mod time_and_run_binding;

#[path = "../timed_signal_map.rs"]
mod timed_signal_map;

#[path = "../timeout_reexec.rs"]
mod timeout_reexec;

#[path = "../toc_parsing.rs"]
mod toc_parsing;

#[path = "../tooltip_appearance_item.rs"]
mod tooltip_appearance_item;

#[path = "../tooltip_azerite_essence.rs"]
mod tooltip_azerite_essence;

#[path = "../tooltip_compare_item.rs"]
mod tooltip_compare_item;

#[path = "../tooltip_cursor_dirty.rs"]
mod tooltip_cursor_dirty;

#[path = "../tooltip_health_bar.rs"]
mod tooltip_health_bar;

#[path = "../tooltip_is_unit.rs"]
mod tooltip_is_unit;

#[path = "../tooltip_unit_rows.rs"]
mod tooltip_unit_rows;

#[path = "../tooltip_item_spell.rs"]
mod tooltip_item_spell;

#[path = "../tooltip_merchant.rs"]
mod tooltip_merchant;

#[path = "../tooltip_mount.rs"]
mod tooltip_mount;

#[path = "../tooltip_residual_prefork.rs"]
mod tooltip_residual_prefork;

#[path = "../tooltip_round7_forever.rs"]
mod tooltip_round7_forever;

#[path = "../tooltip_rust_bypass.rs"]
mod tooltip_rust_bypass;

#[path = "../tooltip_serializer_fields.rs"]
mod tooltip_serializer_fields;

#[path = "../tooltip_show_hide.rs"]
mod tooltip_show_hide;

#[path = "../tooltip_shown_item.rs"]
mod tooltip_shown_item;

#[path = "../tooltip_spell_cooldown_lines.rs"]
mod tooltip_spell_cooldown_lines;

#[path = "../tooltip_text_layout.rs"]
mod tooltip_text_layout;

#[path = "../tooltip_trade_skill.rs"]
mod tooltip_trade_skill;

#[path = "../trade_verbs.rs"]
mod trade_verbs;

#[path = "../trait_spell_catalog.rs"]
mod trait_spell_catalog;

#[path = "../transmog_inventory_slot_consumer.rs"]
mod transmog_inventory_slot_consumer;

#[path = "../ui_fix_69.rs"]
mod ui_fix_69;

#[path = "../ui_fix_70.rs"]
mod ui_fix_70;

#[path = "../ui_fix_83.rs"]
mod ui_fix_83;

#[path = "../ui_widget_forever_records.rs"]
mod ui_widget_forever_records;

#[path = "../ui_widget_panels.rs"]
mod ui_widget_panels;

#[path = "../ui_widget_tug_of_war.rs"]
mod ui_widget_tug_of_war;

#[path = "../unit_player_controlled_or_group_member.rs"]
mod unit_player_controlled_or_group_member;

#[path = "../unit_relationship_defaults.rs"]
mod unit_relationship_defaults;

#[path = "../unit_role_assignment.rs"]
mod unit_role_assignment;

#[path = "../unit_stagger_consumer.rs"]
mod unit_stagger_consumer;

#[path = "../vanilla_mount_errors.rs"]
mod vanilla_mount_errors;

#[path = "../visible_ui_report.rs"]
mod visible_ui_report;

#[path = "../war_mode_desired_setter.rs"]
mod war_mode_desired_setter;

#[path = "../widget_metatable_getters.rs"]
mod widget_metatable_getters;

#[path = "../widgets_b6_u2.rs"]
mod widgets_b6_u2;

#[path = "../window_requests.rs"]
mod window_requests;

#[path = "../workaround_consumer_models.rs"]
mod workaround_consumer_models;

#[path = "../world_loot_compact_unit_consumer.rs"]
mod world_loot_compact_unit_consumer;

#[path = "../wowforever_edit_mode_enums.rs"]
mod wowforever_edit_mode_enums;

#[path = "../wowforever_preferred_interact.rs"]
mod wowforever_preferred_interact;

#[path = "../wowless_generated_aliases.rs"]
mod wowless_generated_aliases;

#[path = "../wowless_loader_templates.rs"]
mod wowless_loader_templates;

#[path = "../wowless_pass.rs"]
mod wowless_pass;

#[path = "../wowless_table_create.rs"]
mod wowless_table_create;

#[path = "../wrap_display_change.rs"]
mod wrap_display_change;

#[path = "../wrath_character_stats.rs"]
mod wrath_character_stats;

#[path = "../wrath_gamma_basemip.rs"]
mod wrath_gamma_basemip;

#[path = "../wrath_inventory_slot_candidates.rs"]
mod wrath_inventory_slot_candidates;

#[path = "../wrath_manual_watch_contract.rs"]
mod wrath_manual_watch_contract;

#[path = "../wrath_scrolling_cursor.rs"]
mod wrath_scrolling_cursor;

#[path = "../wrath_spellbook_boundaries.rs"]
mod wrath_spellbook_boundaries;

#[path = "../wrath_spellbook_tabinfo.rs"]
mod wrath_spellbook_tabinfo;

#[path = "../wrath_text_fonts.rs"]
mod wrath_text_fonts;

#[path = "../xml_handler_argument_names.rs"]
mod xml_handler_argument_names;

#[path = "../xml_parse_tolerance.rs"]
mod xml_parse_tolerance;

#[path = "../xml_script_binding.rs"]
mod xml_script_binding;
