//! Temporary Lua workarounds with explicit retirement paths.

pub(crate) mod classic_startup_defaults;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod legacy_quest_timers;
pub(crate) mod lfg_encounters;
pub(crate) mod pet_spec_catalog_default;

#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_attack_action;
pub(crate) mod wrath_minimap_ping_coordinates;

pub(crate) mod session_exit_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_startup_defaults;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod account_store_set_storefront;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod achievement_search_preview;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod achievement_ui_access_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod addon_compartment_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod addons_beta_policy_defaults;
pub(crate) mod adventure_journal_fallbacks;
pub(crate) mod adventure_map_frame_surface;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod alert_frame_defaults;
pub(crate) mod artifact_ui_show_panel_guard;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod assisted_combat_manager_defaults;
pub(crate) mod auction_house_search_context_aliases;
pub(crate) mod auth_challenge_frame_parent;
#[cfg(any(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
pub(crate) mod auto_complete_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod battle_net_account_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod behavioral_messaging_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod black_market_defaults;
pub(crate) mod c_chat_info_defaults;
pub(crate) mod calendar_defaults;
pub(crate) mod callback_registry_defaults;
pub(crate) mod camera_tutorial_defaults;
pub(crate) mod campaign_covenant_defaults;
pub(crate) mod catalog_shop_inbound_globals;
pub(crate) mod catalog_shop_product_card_defaults;
pub(crate) mod character_create_defaults;
#[cfg(not(feature = "client-retail"))]
#[cfg(any(not(feature = "client-wowforever"), test))]
pub(crate) mod character_frame_surface_refresh;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod character_select_selected_name;
pub(crate) mod character_services_defaults;
pub(crate) mod chat_voice_button_surface;
pub(crate) mod chat_window_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod class_trial_defaults;
pub(crate) mod click_bindings_defaults;
pub(crate) mod client_info_defaults;
pub(crate) mod collections_journal_namespace;
pub(crate) mod color_defaults;
pub(crate) mod combat_log_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod configuration_warnings_defaults;
pub(crate) mod container_default_shapes;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod container_frame_token_tracker;
pub(crate) mod container_portrait_texture;
pub(crate) mod content_tracking_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod contribution_collector_defaults;
pub(crate) mod cooldown_viewer_defaults;
pub(crate) mod cpp_mixin_stubs;
pub(crate) mod damage_meter_scrollbox;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod date_and_time_defaults;
pub(crate) mod debug_environment_defaults;
pub(crate) mod details_saved_variables;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod difficulty_pvp_util_defaults;
#[cfg(any(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
pub(crate) mod dispatcher_callback_defaults;
#[cfg(any(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod dispatcher_surface;
pub(crate) mod dropdown_list_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod dye_color_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod edit_mode_cache_defaults;
pub(crate) mod encounter_state;
pub(crate) mod environment_cleanup_restore;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod equipment_set_lock_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod event_scheduler_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod fog_of_war_pin;
#[cfg(all(test, feature = "client-wowforever"))]
pub(crate) mod forever_bank_capability_defaults;
pub(crate) mod forever_glue_display_defaults;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_startup_capabilities;
pub(crate) mod formatting_utility_defaults;
pub(crate) mod frame_helper_defaults;
pub(crate) mod game_rules_namespace_fallback;
pub(crate) mod game_time_calendar_invites;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod gamepad_cursor_control_defaults;
pub(crate) mod garrison_mission_lists;
pub(crate) mod global_frame_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[cfg(any(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
pub(crate) mod global_placeholder_tables;
pub(crate) mod glue_character_select_defaults;
pub(crate) mod glueparent_uiparent_attributes;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod gossip_poi_defaults;
pub(crate) mod guild_info_namespace_fallback;
pub(crate) mod house_exterior_debug;
pub(crate) mod housing_catalog_state;
pub(crate) mod housing_dashboard_preload;
pub(crate) mod housing_owned_house_requests;
pub(crate) mod inert_global_defaults;
pub(crate) mod inventory_query_defaults;
pub(crate) mod item_button_helper_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod item_quality_color_data_methods;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod item_targeting_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod item_upgrade_availability_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod kiosk_namespace_defaults;
pub(crate) mod legacy_action_bar_globals;
pub(crate) mod legacy_container_globals;
pub(crate) mod legacy_spell_globals;
pub(crate) mod legacy_talent_skill_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod level_link_spell_lock_state;
pub(crate) mod lfg_legacy_defaults;
pub(crate) mod lfg_lock_list;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod loot_journal_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod macro_defaults;
#[cfg(all(not(feature = "client-retail"), not(feature = "client-wowforever")))]
pub(crate) mod main_menu_microbutton_click;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod major_faction_display_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod map_art_help_text_defaults;
pub(crate) mod map_canvas_scroll_container_legacy;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod map_exploration_pin;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod map_group_defaults;
pub(crate) mod map_runtime_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod merchant_filter_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod merchant_raid_defaults;
pub(crate) mod minimap_tracking_defaults;
pub(crate) mod misc_global_frame_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod modified_click_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod mount_journal_dynamic_flight_popup;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod mythic_plus_cache_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod navigation_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod object_api_request_load_callbacks;
pub(crate) mod objective_tracker_quest_header;
#[cfg(all(not(feature = "client-retail"), not(feature = "client-wowforever")))]
pub(crate) mod paging_controls_page_text;
#[cfg(not(feature = "retail-12-0-0"))]
pub(crate) mod party_ai_legacy;
pub(crate) mod party_info_instance_abandon_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod party_info_static_defaults;
pub(crate) mod patch_12_1_inert_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod performance_metric_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod perks_activities_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod perks_program_defaults;
pub(crate) mod pet_battle_action_legality_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod pet_battle_runtime_state;
pub(crate) mod ping_defaults;
pub(crate) mod player_location_defaults;
pub(crate) mod player_spells_onload_backfill;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod pool_constructor_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod possess_info_defaults;
pub(crate) mod post_event_action_button_refresh;
pub(crate) mod post_event_frame_layout;
pub(crate) mod private_aura_state;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod profession_specs_defaults;
pub(crate) mod prototype_dialog_state;
pub(crate) mod proxy_object_factories;
pub(crate) mod ptr_bank_default;
pub(crate) mod pvp_talent_defaults;
pub(crate) mod quest_campaign_header_default;
pub(crate) mod quest_log_mixin;
pub(crate) mod quest_objective_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) mod quest_progress_requirements;
#[cfg(not(feature = "client-wowforever"))]
pub(crate) mod reincarnation_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod reputation_state;
pub(crate) mod restricted_actions_protected;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod scenario_defaults;
pub(crate) mod script_bucket_throttle_limits;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod scripted_animation_effect_defaults;
pub(crate) mod secure_env_global_snapshot;
pub(crate) mod secure_legacy_unit_globals;
pub(crate) mod secure_reference_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod secure_transfer_state;
pub(crate) mod secure_types_defaults;
pub(crate) mod settings_canvas_visibility;
pub(crate) mod settings_surface_defaults;
pub(crate) mod shared_character_services_defaults;
pub(crate) mod shared_xml_anim_mixins;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod shared_xml_utility_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod social_queue_defaults;
pub(crate) mod social_service_defaults;
pub(crate) mod sound_driver_defaults;
pub(crate) mod source_patches;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod spell_book_static_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod spell_metadata_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod spell_static_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod spell_target_defaults;
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-retail",
    feature = "client-wowforever"
)))]
pub(crate) mod startup_condition_capability_defaults;
pub(crate) mod startup_namespace_defaults;
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-retail",
    feature = "client-wowforever"
)))]
pub(crate) mod startup_service_capability_defaults;
pub(crate) mod startup_windows;
pub(crate) mod static_popup_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod store_glue_state;
pub(crate) mod store_public_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod super_track_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod talent_edge_frame_level_sync;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod taxi_map_defaults;
pub(crate) mod texture_file_data_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod tooltip_nineslice_surface;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod tracking_namespace_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod trade_info_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod trade_skill_ui_fallbacks;
pub(crate) mod transmog_outfit_slot_defaults;
#[cfg(any(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
pub(crate) mod transmog_sets_defaults;
pub(crate) mod transmog_util_defaults;
pub(crate) mod ui_frame_manager_defaults;
pub(crate) mod uiparent_managed_frame_mixin;
pub(crate) mod uiparent_onupdate_worklists;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod unit_auras_state;
pub(crate) mod unit_position_frame_mixin;
pub(crate) mod unit_stagger_defaults;
pub(crate) mod unit_threat_defaults;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod video_options_state;
pub(crate) mod vignette_pin_template;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod world_service_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_arena_roster;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_trade_skill_filters;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) mod zone_story_default;

pub(crate) mod retail_spellbook_legacy;
