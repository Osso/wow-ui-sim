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

#[path = "../absent_namespaces.rs"]
mod absent_namespaces;

#[path = "../action_bar_drag.rs"]
mod action_bar_drag;

#[path = "../action_bar_tree.rs"]
mod action_bar_tree;

#[path = "../action_cooldown_output_restriction.rs"]
mod action_cooldown_output_restriction;

#[path = "../action_repeat_active.rs"]
mod action_repeat_active;

#[path = "../action_usability_supplied.rs"]
mod action_usability_supplied;

#[path = "../admin_identity_api.rs"]
mod admin_identity_api;

#[path = "../admin_pvp_guild_api.rs"]
mod admin_pvp_guild_api;

#[path = "../admin_set_spec_event.rs"]
mod admin_set_spec_event;

#[path = "../animation_anim.rs"]
mod animation_anim;

#[path = "../animation_on_update.rs"]
mod animation_on_update;

#[path = "../animation_order_changes.rs"]
mod animation_order_changes;

#[path = "../animation_transforms.rs"]
mod animation_transforms;

#[path = "../api_gaps36_consumers.rs"]
mod api_gaps36_consumers;

#[path = "../api_gaps50_communities.rs"]
mod api_gaps50_communities;

#[path = "../api_gaps_47_consumers.rs"]
mod api_gaps_47_consumers;

#[path = "../api_gaps_81_bindings.rs"]
mod api_gaps_81_bindings;

#[path = "../api_gaps_90.rs"]
mod api_gaps_90;

#[path = "../archaeology_dig_site.rs"]
mod archaeology_dig_site;

#[path = "../archaeology_race_summary.rs"]
mod archaeology_race_summary;

#[path = "../arena_opponent_queries.rs"]
mod arena_opponent_queries;

#[path = "../auction_chat_consumer_regressions.rs"]
mod auction_chat_consumer_regressions;

#[path = "../aura_expiration_time.rs"]
mod aura_expiration_time;

#[path = "../aura_table_shape.rs"]
mod aura_table_shape;

#[path = "../battle_net_friend_social.rs"]
mod battle_net_friend_social;

#[path = "../battlefield_verbs.rs"]
mod battlefield_verbs;

#[path = "../binding_bodies.rs"]
mod binding_bodies;

#[path = "../black_market_model.rs"]
mod black_market_model;

#[path = "../blizzard_auction_house_browse_query.rs"]
mod blizzard_auction_house_browse_query;

#[path = "../blizzard_auction_house_cancel_auction.rs"]
mod blizzard_auction_house_cancel_auction;

#[path = "../blizzard_auction_house_static_popups.rs"]
mod blizzard_auction_house_static_popups;

#[path = "../blizzard_auth_challenge_ui_onload.rs"]
mod blizzard_auth_challenge_ui_onload;

#[path = "../blizzard_auth_challenge_ui_tab.rs"]
mod blizzard_auth_challenge_ui_tab;

#[path = "../blizzard_auto_complete_hide_restores_arrows.rs"]
mod blizzard_auto_complete_hide_restores_arrows;

#[path = "../blizzard_auto_complete_increment.rs"]
mod blizzard_auto_complete_increment;

#[path = "../blizzard_auto_complete_lists.rs"]
mod blizzard_auto_complete_lists;

#[path = "../blizzard_auto_complete_popup_list_row_click.rs"]
mod blizzard_auto_complete_popup_list_row_click;

#[path = "../blizzard_auto_complete_popup_list_row_leave.rs"]
mod blizzard_auto_complete_popup_list_row_leave;

#[path = "../blizzard_azerite_essence_ui_pending_activation_event.rs"]
mod blizzard_azerite_essence_ui_pending_activation_event;

#[path = "../blizzard_azerite_essence_ui_starts_animation_frame.rs"]
mod blizzard_azerite_essence_ui_starts_animation_frame;

#[path = "../blizzard_azerite_respec_ui_button_disabled_tooltip.rs"]
mod blizzard_azerite_respec_ui_button_disabled_tooltip;

#[path = "../blizzard_azerite_respec_ui_selection_event_clears_slot.rs"]
mod blizzard_azerite_respec_ui_selection_event_clears_slot;

#[path = "../blizzard_azerite_respec_ui_uipanel_registration.rs"]
mod blizzard_azerite_respec_ui_uipanel_registration;

#[path = "../blizzard_catalog_shop_loads.rs"]
mod blizzard_catalog_shop_loads;

#[path = "../blizzard_client_saved_variables_loads.rs"]
mod blizzard_client_saved_variables_loads;

#[path = "../blizzard_code_of_conduct_loads.rs"]
mod blizzard_code_of_conduct_loads;

#[path = "../blizzard_cooldown_broadcaster_loads.rs"]
mod blizzard_cooldown_broadcaster_loads;

#[path = "../blizzard_core_frame_lane.rs"]
mod blizzard_core_frame_lane;

#[path = "../blizzard_covenant_toasts_loads.rs"]
mod blizzard_covenant_toasts_loads;

#[path = "../blizzard_cuf_profiles_loads.rs"]
mod blizzard_cuf_profiles_loads;

#[path = "../blizzard_debug_tools_loads.rs"]
mod blizzard_debug_tools_loads;

#[path = "../blizzard_delves_companion_configuration_loads.rs"]
mod blizzard_delves_companion_configuration_loads;

#[path = "../blizzard_deprecated_guild_script_loads.rs"]
mod blizzard_deprecated_guild_script_loads;

#[path = "../blizzard_durability_frame_loads.rs"]
mod blizzard_durability_frame_loads;

#[path = "../blizzard_flight_map_loads.rs"]
mod blizzard_flight_map_loads;

#[path = "../blizzard_frame_xml_util_loads.rs"]
mod blizzard_frame_xml_util_loads;

#[path = "../blizzard_garrison_ui_loads.rs"]
mod blizzard_garrison_ui_loads;

#[path = "../blizzard_glue_xml_base_loads.rs"]
mod blizzard_glue_xml_base_loads;

#[path = "../blizzard_housing_event_handler_loads.rs"]
mod blizzard_housing_event_handler_loads;

#[path = "../blizzard_item_socketing_ui_loads.rs"]
mod blizzard_item_socketing_ui_loads;

#[path = "../blizzard_level_up_display_loads.rs"]
mod blizzard_level_up_display_loads;

#[path = "../blizzard_object_api_loads.rs"]
mod blizzard_object_api_loads;

#[path = "../blizzard_party_pose_ui_loads.rs"]
mod blizzard_party_pose_ui_loads;

#[path = "../blizzard_pet_battle_ui_loads.rs"]
mod blizzard_pet_battle_ui_loads;

#[path = "../blizzard_private_auras_ui_loads.rs"]
mod blizzard_private_auras_ui_loads;

#[path = "../blizzard_ptr_feedback_glue_loads.rs"]
mod blizzard_ptr_feedback_glue_loads;

#[path = "../blizzard_pvp_state_consumers.rs"]
mod blizzard_pvp_state_consumers;

#[path = "../blizzard_pvp_ui_loads.rs"]
mod blizzard_pvp_ui_loads;

#[path = "../blizzard_quick_keybind_loads.rs"]
mod blizzard_quick_keybind_loads;

#[path = "../blizzard_raid_frame_loads.rs"]
mod blizzard_raid_frame_loads;

#[path = "../blizzard_recruit_a_friend_loads.rs"]
mod blizzard_recruit_a_friend_loads;

#[path = "../blizzard_settings_definitions_frame_loads.rs"]
mod blizzard_settings_definitions_frame_loads;

#[path = "../blizzard_settings_loads.rs"]
mod blizzard_settings_loads;

#[path = "../blizzard_shared_xml_loads.rs"]
mod blizzard_shared_xml_loads;

#[path = "../blizzard_status_ui_loads.rs"]
mod blizzard_status_ui_loads;

#[path = "../blizzard_timerunning_character_create_loads.rs"]
mod blizzard_timerunning_character_create_loads;

#[path = "../blizzard_transmog_loads.rs"]
mod blizzard_transmog_loads;

#[path = "../blizzard_ui_blizzard_accountsaveui.rs"]
mod blizzard_ui_blizzard_accountsaveui;

#[path = "../blizzard_ui_blizzard_achievementui.rs"]
mod blizzard_ui_blizzard_achievementui;

#[path = "../blizzard_unit_popup_shared_loads.rs"]
mod blizzard_unit_popup_shared_loads;

#[path = "../blizzard_weekly_rewards_loads.rs"]
mod blizzard_weekly_rewards_loads;

#[path = "../bounded_process.rs"]
mod bounded_process;

#[path = "../c_achievement_info_probes.rs"]
mod c_achievement_info_probes;

#[path = "../c_auction_house_sell_cancel.rs"]
mod c_auction_house_sell_cancel;

#[path = "../c_azerite_empowered_item.rs"]
mod c_azerite_empowered_item;

#[path = "../c_azerite_essence.rs"]
mod c_azerite_essence;

#[path = "../c_item_probes.rs"]
mod c_item_probes;

#[path = "../c_map_exploration_info.rs"]
mod c_map_exploration_info;

#[path = "../c_quest_log_defaults_probes.rs"]
mod c_quest_log_defaults_probes;

#[path = "../c_restricted_actions_probes.rs"]
mod c_restricted_actions_probes;

#[path = "../c_scenario_info_probes.rs"]
mod c_scenario_info_probes;

#[path = "../c_spell_static_fallbacks.rs"]
mod c_spell_static_fallbacks;

#[path = "../c_transmog_heirloom_api.rs"]
mod c_transmog_heirloom_api;

#[path = "../c_warband_scene_api.rs"]
mod c_warband_scene_api;

#[path = "../cast_events_identity.rs"]
mod cast_events_identity;

#[path = "../cf2_pvp_completion.rs"]
mod cf2_pvp_completion;

#[path = "../cfactory_m1_conditions.rs"]
mod cfactory_m1_conditions;

#[path = "../cfactory_party_minlevel.rs"]
mod cfactory_party_minlevel;

#[path = "../channel_reentrancy.rs"]
mod channel_reentrancy;

#[path = "../chat_expression_consumer.rs"]
mod chat_expression_consumer;

#[path = "../chat_frame.rs"]
mod chat_frame;

#[path = "../chat_frame_util.rs"]
mod chat_frame_util;

#[path = "../chat_frame_util_open_chat.rs"]
mod chat_frame_util_open_chat;

#[path = "../chat_type_colors.rs"]
mod chat_type_colors;

#[path = "../classic_channels.rs"]
mod classic_channels;

#[path = "../classic_engraving.rs"]
mod classic_engraving;

#[path = "../classic_guild_bank_permissions.rs"]
mod classic_guild_bank_permissions;

#[path = "../classic_guild_roster_selection.rs"]
mod classic_guild_roster_selection;

#[path = "../classic_item_text_and_petition.rs"]
mod classic_item_text_and_petition;

#[path = "../classic_skill_button_text.rs"]
mod classic_skill_button_text;

#[path = "../color_curve_semantics.rs"]
mod color_curve_semantics;

#[path = "../color_globals.rs"]
mod color_globals;

#[path = "../combat_audio_forever_settings.rs"]
mod combat_audio_forever_settings;

#[path = "../combat_verbs.rs"]
mod combat_verbs;

#[path = "../currency_info_probes.rs"]
mod currency_info_probes;

#[path = "../currency_list_probes.rs"]
mod currency_list_probes;

#[path = "../currency_transfer_activity.rs"]
mod currency_transfer_activity;

#[path = "../cursor_model_api.rs"]
mod cursor_model_api;

#[path = "../death_recap_link.rs"]
mod death_recap_link;

#[path = "../delves_api_inputs.rs"]
mod delves_api_inputs;

#[path = "../display_channel_session.rs"]
mod display_channel_session;

#[path = "../documented_catalog_lists.rs"]
mod documented_catalog_lists;

#[path = "../duration_core.rs"]
mod duration_core;

#[path = "../duration_numeric_formatters.rs"]
mod duration_numeric_formatters;

#[path = "../duration_text_binding_tick.rs"]
mod duration_text_binding_tick;

#[path = "../editmode_initial_anchors.rs"]
mod editmode_initial_anchors;

#[path = "../ellesmere_aura_fixture.rs"]
mod ellesmere_aura_fixture;

#[path = "../encounter_timeline_script.rs"]
mod encounter_timeline_script;

#[path = "../enum_isolation.rs"]
mod enum_isolation;

#[path = "../equipment_set_command.rs"]
mod equipment_set_command;

#[path = "../error_handler.rs"]
mod error_handler;

#[path = "../fallback_retirement.rs"]
mod fallback_retirement;

#[path = "../fog_of_war_pin_scope.rs"]
mod fog_of_war_pin_scope;

#[path = "../fontstring_line_height.rs"]
mod fontstring_line_height;

#[path = "../forbidden_template_scope.rs"]
mod forbidden_template_scope;

#[path = "../forever_aura_caster_guid.rs"]
mod forever_aura_caster_guid;

#[path = "../forever_aura_secrecy_predicate.rs"]
mod forever_aura_secrecy_predicate;

#[path = "../forever_class_talent_identity.rs"]
mod forever_class_talent_identity;

#[path = "../forever_flyout_catalog.rs"]
mod forever_flyout_catalog;

#[cfg(feature = "optional-tests")]
#[path = "../forever_gamepad_enabled.rs"]
mod forever_gamepad_enabled;

#[path = "../forever_gaps33.rs"]
mod forever_gaps33;

#[path = "../forever_item_button_helpers.rs"]
mod forever_item_button_helpers;

#[path = "../forever_login_catalog_defaults.rs"]
mod forever_login_catalog_defaults;

#[path = "../forever_pvp_and_guild_requests.rs"]
mod forever_pvp_and_guild_requests;

#[path = "../forever_quest_dialog_requests.rs"]
mod forever_quest_dialog_requests;

#[path = "../forever_quest_log_reward_details.rs"]
mod forever_quest_log_reward_details;

#[path = "../forever_social_requests.rs"]
mod forever_social_requests;

#[path = "../forever_spec_group_config.rs"]
mod forever_spec_group_config;

#[path = "../forever_trade_and_letters.rs"]
mod forever_trade_and_letters;

#[path = "../forever_wardrobe_weapon_slots.rs"]
mod forever_wardrobe_weapon_slots;

#[path = "../frame_creation_checkbutton.rs"]
mod frame_creation_checkbutton;

#[path = "../friend_info_exact.rs"]
mod friend_info_exact;

#[path = "../friend_list_who.rs"]
mod friend_list_who;

#[path = "../full_lockdown.rs"]
mod full_lockdown;

#[path = "../garrison_combat_log_spell_info.rs"]
mod garrison_combat_log_spell_info;

#[path = "../get_ticks_per_second.rs"]
mod get_ticks_per_second;

#[path = "../glue_credits.rs"]
mod glue_credits;

#[path = "../glue_login_classic_characters.rs"]
mod glue_login_classic_characters;

#[path = "../glue_state_r88ad.rs"]
mod glue_state_r88ad;

#[path = "../group_loot_timer_container.rs"]
mod group_loot_timer_container;

#[path = "../guild_bank_auto_store.rs"]
mod guild_bank_auto_store;

#[path = "../guild_bank_message_colors.rs"]
mod guild_bank_message_colors;

#[path = "../guild_invite_preference.rs"]
mod guild_invite_preference;

#[path = "../guild_member_list_dropdown.rs"]
mod guild_member_list_dropdown;

#[path = "../guild_tabard.rs"]
mod guild_tabard;

#[path = "../housing_catalog_filters.rs"]
mod housing_catalog_filters;

#[path = "../housing_customize_mode.rs"]
mod housing_customize_mode;

#[path = "../housing_layout_blueprints.rs"]
mod housing_layout_blueprints;

#[path = "../i13_admin.rs"]
mod i13_admin;

#[path = "../interaction_dialogs.rs"]
mod interaction_dialogs;

#[path = "../interaction_npc.rs"]
mod interaction_npc;

#[path = "../inventory_purchase_inferred.rs"]
mod inventory_purchase_inferred;

#[path = "../item_conduit_location.rs"]
mod item_conduit_location;

#[path = "../item_equip_by_name_consumer.rs"]
mod item_equip_by_name_consumer;

#[path = "../item_collection_rows.rs"]
mod item_collection_rows;

#[path = "../item_inventory_type.rs"]
mod item_inventory_type;

#[path = "../item_socket_lines.rs"]
mod item_socket_lines;

#[path = "../item_spec_builder.rs"]
mod item_spec_builder;

#[path = "../item_state_rows.rs"]
mod item_state_rows;

#[path = "../item_condition_rows.rs"]
mod item_condition_rows;

#[path = "../item_use_confirmation_consumer.rs"]
mod item_use_confirmation_consumer;

#[path = "../keep_models_81.rs"]
mod keep_models_81;

#[path = "../keep_models_91.rs"]
mod keep_models_91;

#[path = "../key_dispatch.rs"]
mod key_dispatch;

#[path = "../layout_size_changed.rs"]
mod layout_size_changed;

#[path = "../level_link.rs"]
mod level_link;

#[path = "../lfd_role_restrictions_consumer.rs"]
mod lfd_role_restrictions_consumer;

#[path = "../lfg_info_premade.rs"]
mod lfg_info_premade;

#[path = "../lfg_list_counts.rs"]
mod lfg_list_counts;

#[path = "../live_event_clicks.rs"]
mod live_event_clicks;

#[path = "../live_fallback_client_identity.rs"]
mod live_fallback_client_identity;

#[path = "../loading_screen_events.rs"]
mod loading_screen_events;

#[path = "../lua_error_messages.rs"]
mod lua_error_messages;

#[path = "../macro_panel_mutations.rs"]
mod macro_panel_mutations;

#[path = "../mainline_season_profession_queries.rs"]
mod mainline_season_profession_queries;

#[path = "../major_faction_journeys.rs"]
mod major_faction_journeys;

#[path = "../map_regions.rs"]
mod map_regions;

#[path = "../message_frame_port.rs"]
mod message_frame_port;

#[path = "../methods_set_to_defaults.rs"]
mod methods_set_to_defaults;

#[path = "../methods_texture.rs"]
mod methods_texture;

#[path = "../misc_global_frame_bootstrap_boundaries.rs"]
mod misc_global_frame_bootstrap_boundaries;

#[path = "../mists_engraving_settings.rs"]
mod mists_engraving_settings;

#[path = "../mists_font_loading.rs"]
mod mists_font_loading;

#[path = "../mists_legacy_service_panel_interactions.rs"]
mod mists_legacy_service_panel_interactions;

#[path = "../mists_lfg_eye.rs"]
mod mists_lfg_eye;

#[path = "../mists_load_with_order.rs"]
mod mists_load_with_order;

#[path = "../mists_nameplates_panel.rs"]
mod mists_nameplates_panel;

#[cfg(feature = "optional-tests")]
#[path = "../mists_panel_script_guards.rs"]
mod mists_panel_script_guards;

#[path = "../mists_release_proof_docs.rs"]
mod mists_release_proof_docs;

#[path = "../mists_talents.rs"]
mod mists_talents;

#[path = "../mists_trainer_api.rs"]
mod mists_trainer_api;

#[path = "../mists_wardrobe_panel.rs"]
mod mists_wardrobe_panel;

#[path = "../modern_difficulty.rs"]
mod modern_difficulty;

#[path = "../modifier_keys.rs"]
mod modifier_keys;

#[path = "../mount_item_player_choice.rs"]
mod mount_item_player_choice;

#[path = "../nameplate_hit_test_insets.rs"]
mod nameplate_hit_test_insets;

#[path = "../namespace_member_absence.rs"]
mod namespace_member_absence;

#[path = "../namespace_stubs_patched.rs"]
mod namespace_stubs_patched;

#[path = "../native_fallback_providers.rs"]
mod native_fallback_providers;

#[path = "../next125aura.rs"]
mod next125aura;

#[path = "../numeric_rule_formatter.rs"]
mod numeric_rule_formatter;

#[path = "../p1127_model_collision.rs"]
mod p1127_model_collision;

#[path = "../p1200_global_security.rs"]
mod p1200_global_security;

#[path = "../p1200_rest_catalogs.rs"]
mod p1200_rest_catalogs;

#[path = "../p1207_b14_tooltip.rs"]
mod p1207_b14_tooltip;

#[path = "../p1207_housing_names.rs"]
mod p1207_housing_names;

#[path = "../parent_sub.rs"]
mod parent_sub;

#[path = "../party_connection.rs"]
mod party_connection;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_0_2_publication_sweep.rs"]
mod patch_10_0_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_1_7_template_attributes.rs"]
mod patch_10_1_7_template_attributes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_6_cached_surfaces.rs"]
mod patch_10_2_6_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_10_2_6_publication_fixes.rs"]
mod patch_10_2_6_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_0_7_publication_sweep.rs"]
mod patch_11_0_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_11_2_7_publication_sweep.rs"]
mod patch_11_2_7_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_globals.rs"]
mod patch_12_0_1_globals;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_1_utilities.rs"]
mod patch_12_0_1_utilities;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_5_outfit_catalog.rs"]
mod patch_12_0_5_outfit_catalog;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_0_7_duration_text_binding.rs"]
mod patch_12_0_7_duration_text_binding;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_singles.rs"]
mod patch_12_1_0_singles;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_surface_closures.rs"]
mod patch_12_1_0_surface_closures;

#[cfg(feature = "optional-tests")]
#[path = "../patch_12_1_0_xml.rs"]
mod patch_12_1_0_xml;

#[cfg(feature = "optional-tests")]
#[path = "../patch_3_2_0_publication_sweep.rs"]
mod patch_3_2_0_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_4_1_0_publication_sweep.rs"]
mod patch_4_1_0_publication_sweep;

#[path = "../patch_5_4_7_behavior.rs"]
mod patch_5_4_7_behavior;

#[cfg(feature = "optional-tests")]
#[path = "../patch_6_0_2_publication_sweep.rs"]
mod patch_6_0_2_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_0_1_publication_sweep.rs"]
mod patch_7_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_0_3_publication_sweep.rs"]
mod patch_7_0_3_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_2_5_garrison_trees.rs"]
mod patch_7_2_5_garrison_trees;

#[cfg(feature = "optional-tests")]
#[path = "../patch_7_3_2_session_protection.rs"]
mod patch_7_3_2_session_protection;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_0_1_publication_sweep.rs"]
mod patch_8_0_1_publication_sweep;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_5_cached_surfaces.rs"]
mod patch_8_2_5_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_2_5_publication_fixes.rs"]
mod patch_8_2_5_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_3_0_cached_surfaces.rs"]
mod patch_8_3_0_cached_surfaces;

#[cfg(feature = "optional-tests")]
#[path = "../patch_8_3_0_publication_fixes.rs"]
mod patch_8_3_0_publication_fixes;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_2_retirements.rs"]
mod patch_9_0_2_retirements;

#[cfg(feature = "optional-tests")]
#[path = "../patch_9_0_5_publication_sweep.rs"]
mod patch_9_0_5_publication_sweep;

#[path = "../personal_resource_display_fill.rs"]
mod personal_resource_display_fill;

#[path = "../pet_battle_runtime_consumers.rs"]
mod pet_battle_runtime_consumers;

#[path = "../pet_battles.rs"]
mod pet_battles;

#[path = "../pet_spell_texts.rs"]
mod pet_spell_texts;

#[path = "../ping_secure_restrictions.rs"]
mod ping_secure_restrictions;

#[path = "../player_probes.rs"]
mod player_probes;

#[path = "../player_requests.rs"]
mod player_requests;

#[path = "../ptr_retail_model_registrations.rs"]
mod ptr_retail_model_registrations;

#[path = "../quest_dialog_requirements.rs"]
mod quest_dialog_requirements;

#[path = "../quest_log_actions.rs"]
mod quest_log_actions;

#[path = "../quest_log_map_selection_preservation.rs"]
mod quest_log_map_selection_preservation;

#[path = "../quest_reward_favor.rs"]
mod quest_reward_favor;

#[path = "../recent_allies_location_preference.rs"]
mod recent_allies_location_preference;

#[path = "../rendering_pipeline.rs"]
mod rendering_pipeline;

#[path = "../reputation_index_zero.rs"]
mod reputation_index_zero;

#[path = "../retail_70448_startup_roots.rs"]
mod retail_70448_startup_roots;

#[path = "../retail_dialogue_ui_gamepad_surface.rs"]
mod retail_dialogue_ui_gamepad_surface;

#[path = "../retail_garrison_minimap_consumer.rs"]
mod retail_garrison_minimap_consumer;

#[path = "../retail_ui86_panels.rs"]
mod retail_ui86_panels;

#[path = "../retail_visible_ui_audit6.rs"]
mod retail_visible_ui_audit6;

#[path = "../rot_damage.rs"]
mod rot_damage;

#[path = "../screen_clamp_state.rs"]
mod screen_clamp_state;

#[path = "../secret_selector_aura_duration.rs"]
mod secret_selector_aura_duration;

#[path = "../should_know_unit_health.rs"]
mod should_know_unit_health;

#[path = "../slider_range_lifecycle.rs"]
mod slider_range_lifecycle;

#[path = "../social_restriction_consumers.rs"]
mod social_restriction_consumers;

#[path = "../spell_link_glyph_security.rs"]
mod spell_link_glyph_security;

#[path = "../spell_macro_verbs.rs"]
mod spell_macro_verbs;

#[path = "../spell_max_cumulative_aura_applications.rs"]
mod spell_max_cumulative_aura_applications;

#[path = "../stable_pet_info.rs"]
mod stable_pet_info;

#[path = "../stable_pet_info_surface.rs"]
mod stable_pet_info_surface;

#[path = "../startup_navigation_bootstrap_boundaries.rs"]
mod startup_navigation_bootstrap_boundaries;

#[path = "../startup_warnings.rs"]
mod startup_warnings;

#[path = "../store_anchor_regression.rs"]
mod store_anchor_regression;

#[path = "../string_util_hyperlinks.rs"]
mod string_util_hyperlinks;

#[path = "../string_util_space_limit_security.rs"]
mod string_util_space_limit_security;

#[path = "../stub_c_container_frame_ownership.rs"]
mod stub_c_container_frame_ownership;

#[path = "../stub_f_worldmap_display_state.rs"]
mod stub_f_worldmap_display_state;

#[path = "../stub_o_notice_owner.rs"]
mod stub_o_notice_owner;

#[path = "../stub_o_source_ownership.rs"]
mod stub_o_source_ownership;

#[path = "../test_addon.rs"]
mod test_addon;

#[path = "../test_collections.rs"]
mod test_collections;

#[path = "../test_cvar_display_settings.rs"]
mod test_cvar_display_settings;

#[path = "../test_keybindings_targeting.rs"]
mod test_keybindings_targeting;

#[path = "../test_mail.rs"]
mod test_mail;

#[path = "../test_sim_commands.rs"]
mod test_sim_commands;

#[path = "../texture_alpha.rs"]
mod texture_alpha;

#[path = "../texture_atlas_regressions.rs"]
mod texture_atlas_regressions;

#[path = "../texture_slice_state.rs"]
mod texture_slice_state;

#[path = "../texture_wrap_modes.rs"]
mod texture_wrap_modes;

#[path = "../tfilter_api.rs"]
mod tfilter_api;

#[path = "../tooltip_aura_instance_security.rs"]
mod tooltip_aura_instance_security;

#[path = "../tooltip_azerite_power.rs"]
mod tooltip_azerite_power;

#[path = "../tooltip_data_loot_consumer.rs"]
mod tooltip_data_loot_consumer;

#[path = "../tooltip_immediate_lines.rs"]
mod tooltip_immediate_lines;

#[path = "../tooltip_item_descriptor_scaling.rs"]
mod tooltip_item_descriptor_scaling;

#[path = "../tooltip_quest_item_missing_sources.rs"]
mod tooltip_quest_item_missing_sources;

#[path = "../tooltip_recipe_rank_info.rs"]
mod tooltip_recipe_rank_info;

#[path = "../tooltip_set_owner.rs"]
mod tooltip_set_owner;

#[path = "../tooltip_socketed_relic.rs"]
mod tooltip_socketed_relic;

#[path = "../tooltip_unit_aura_units.rs"]
mod tooltip_unit_aura_units;

#[path = "../tooltip_unit_name_color.rs"]
mod tooltip_unit_name_color;

#[path = "../tooltip_world_cursor.rs"]
mod tooltip_world_cursor;

#[path = "../toplevel_render_groups.rs"]
mod toplevel_render_groups;

#[path = "../totem_defaults.rs"]
mod totem_defaults;

#[path = "../trade_info.rs"]
mod trade_info;

#[path = "../transmog_outfit_transactions.rs"]
mod transmog_outfit_transactions;

#[path = "../transmog_outfit_visuals.rs"]
mod transmog_outfit_visuals;

#[path = "../ui_fix_64.rs"]
mod ui_fix_64;

#[path = "../ui_fix_71.rs"]
mod ui_fix_71;

#[path = "../ui_widget_bullet_text_list_api_red.rs"]
mod ui_widget_bullet_text_list_api_red;

#[path = "../ui_widget_double_icon_selector.rs"]
mod ui_widget_double_icon_selector;

#[path = "../ui_widget_item_display.rs"]
mod ui_widget_item_display;

#[path = "../ui_widget_manager_lifecycle.rs"]
mod ui_widget_manager_lifecycle;

#[path = "../ui_widget_spacer.rs"]
mod ui_widget_spacer;

#[path = "../unit_auras_private.rs"]
mod unit_auras_private;

#[path = "../unit_frame_layer_probe.rs"]
mod unit_frame_layer_probe;

#[path = "../unit_has_power_type.rs"]
mod unit_has_power_type;

#[path = "../unit_relation_probes.rs"]
mod unit_relation_probes;

#[path = "../unresolved_anchor_skip.rs"]
mod unresolved_anchor_skip;

#[path = "../vertex_color_animation.rs"]
mod vertex_color_animation;

#[path = "../visible_ui_cod.rs"]
mod visible_ui_cod;

#[path = "../visible_ui_slash.rs"]
mod visible_ui_slash;

#[path = "../voice_chat_speak_text.rs"]
mod voice_chat_speak_text;

#[path = "../voice_speak_for_me_consumer.rs"]
mod voice_speak_for_me_consumer;

#[path = "../weekly_vault_season.rs"]
mod weekly_vault_season;

#[path = "../widget_methods_colorselect.rs"]
mod widget_methods_colorselect;

#[path = "../widgets_b6_u1.rs"]
mod widgets_b6_u1;

#[path = "../workarounds_bags.rs"]
mod workarounds_bags;

#[path = "../world_social_consumers.rs"]
mod world_social_consumers;

#[path = "../wowforever_global_strings.rs"]
mod wowforever_global_strings;

#[cfg(feature = "optional-tests")]
#[path = "../wowforever_graveyard.rs"]
mod wowforever_graveyard;

#[path = "../wowforever_has_key.rs"]
mod wowforever_has_key;

#[path = "../wowforever_lfg.rs"]
mod wowforever_lfg;

#[path = "../wowforever_quest_offer_acceptance.rs"]
mod wowforever_quest_offer_acceptance;

#[path = "../wowforever_securecopy.rs"]
mod wowforever_securecopy;

#[path = "../wowless_loader_toc_precedence.rs"]
mod wowless_loader_toc_precedence;

#[path = "../wowtoken_secure.rs"]
mod wowtoken_secure;

#[path = "../wrath_big_defensive_publication.rs"]
mod wrath_big_defensive_publication;

#[path = "../wrath_guild_info.rs"]
mod wrath_guild_info;

#[path = "../wrath_old_globals.rs"]
mod wrath_old_globals;

#[path = "../wrath_pvp_window.rs"]
mod wrath_pvp_window;

#[path = "../wrath_rune_types.rs"]
mod wrath_rune_types;

#[path = "../wrath_setup_leader.rs"]
mod wrath_setup_leader;

#[path = "../wrath_unmasked_video.rs"]
mod wrath_unmasked_video;

#[path = "../wrath_window_resolution.rs"]
mod wrath_window_resolution;

#[path = "../xml_animation_group_onload.rs"]
mod xml_animation_group_onload;
