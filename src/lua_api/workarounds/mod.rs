//! Post-load workarounds that are still required on the live rilua path.

mod logging;
mod permanent;
mod runtime_surfaces;
mod temporary;
pub(crate) use temporary::legacy_talent_skill_defaults::get_legacy_talent_info;
pub(crate) use temporary::lfg_encounters::get_search_result_encounter_info;
pub(crate) use temporary::minimap_tracking_defaults::RETAIL_TRACKING_DEFAULT_MASK;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) use temporary::pvp_talent_defaults::pvp_slot_default;
pub(crate) use temporary::quest_campaign_header_default::update_campaign_headers;
pub(crate) use temporary::secure_env_global_snapshot::{
    copy_globals_into_secureenv_without_publication_evidence,
    refresh_missing_globals_for_secure_addon,
};
pub(crate) use temporary::secure_legacy_unit_globals::copy_legacy_unit_globals_to_secureenv;

#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_attack_action;
pub(crate) use temporary::wrath_minimap_ping_coordinates;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::{wrath_arena_roster, wrath_trade_skill_filters};

pub(crate) use temporary::classic_startup_defaults::register_all as register_classic_startup_defaults;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use temporary::legacy_quest_timers::register_all as register_legacy_quest_timers;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_startup_defaults;

pub(crate) use temporary::client_info_defaults::CLASSIC_EXPANSION_LEVEL;
pub(crate) use temporary::environment_cleanup_restore::restore_post_cleanup_globals;
pub(crate) use temporary::game_time_calendar_invites::register_secure_environment_base;
#[cfg(not(feature = "retail-12-0-0"))]
pub(crate) use temporary::party_ai_legacy::unit_in_party_is_ai;
pub(crate) use temporary::pet_spec_catalog_default::default_catalog as default_pet_spec_catalog;
pub(crate) use temporary::session_exit_defaults::register_all as register_session_exit_defaults;
pub(crate) use temporary::source_patches::patch_lua_source;

use logging::log_step;
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) use runtime_surfaces::patch_account_store_set_storefront;
pub use runtime_surfaces::patch_uiparent_managed_frame_mixin;
use runtime_surfaces::*;
pub(crate) use runtime_surfaces::{
    patch_glueparent_uiparent_attributes, patch_playerspells_onload_backfill,
    patch_quest_log_mixin, patch_shared_xml_anim_mixins, patch_unit_position_frame_mixin,
};

struct WorkaroundStep {
    label: &'static str,
    apply: fn(&crate::lua_api::WowLuaEnv),
}

const POST_LOAD_WORKAROUNDS: &[WorkaroundStep] = &[
    WorkaroundStep {
        label: "patch_edit_mode_manager",
        apply: patch_edit_mode_manager,
    },
    WorkaroundStep {
        label: "init_edit_mode_layout",
        apply: init_edit_mode_layout,
    },
    #[cfg(all(not(feature = "client-retail"), not(feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_ui_parent_panel_toggles",
        apply: patch_ui_parent_panel_toggles,
    },
    WorkaroundStep {
        label: "patch_uiparent_onupdate_worklists",
        apply: patch_uiparent_onupdate_worklists,
    },
    WorkaroundStep {
        label: "init_chat_type_colors",
        apply: init_chat_type_colors,
    },
    WorkaroundStep {
        label: "patch_chat_voice_button_surface",
        apply: patch_chat_voice_button_surface,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_character_select_selected_name",
        apply: patch_character_select_selected_name,
    },
    WorkaroundStep {
        label: "patch_character_create_defaults",
        apply: patch_character_create_defaults,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_character_frame_title_refresh",
        apply: patch_character_frame_title_refresh,
    },
    WorkaroundStep {
        label: "patch_vignette_pin_template",
        apply: patch_vignette_pin_template,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_fog_of_war_pin_mixin",
        apply: patch_fog_of_war_pin_mixin,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_map_exploration_pin_mixin",
        apply: patch_map_exploration_pin_mixin,
    },
    WorkaroundStep {
        label: "ensure_adventure_map_frame_surface",
        apply: ensure_adventure_map_frame_surface,
    },
    #[cfg(all(not(feature = "client-retail"), not(feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_paging_controls_page_text",
        apply: patch_paging_controls_page_text,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_talent_edge_frame_level_sync",
        apply: patch_talent_edge_frame_level_sync,
    },
    WorkaroundStep {
        label: "patch_catalog_shop_product_card_defaults",
        apply: patch_catalog_shop_product_card_defaults,
    },
    // Retail and Forever Minimap bind the original invite-count handlers.
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_game_time_defaults",
        apply: patch_game_time_defaults,
    },
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_tooltip_nineslice_surface",
        apply: patch_tooltip_nineslice_surface,
    },
    // Retail and Forever startup dispatch per-addon ADDON_LOADED and own this XML frame.
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_container_frame_token_tracker",
        apply: patch_container_frame_token_tracker,
    },
    WorkaroundStep {
        label: "patch_achievement_display_set_achievements",
        apply: patch_achievement_display_set_achievements,
    },
    WorkaroundStep {
        label: "patch_housing_dashboard_preload",
        apply: patch_housing_dashboard_preload_from_env,
    },
    WorkaroundStep {
        label: "patch_lfg_lock_list",
        apply: patch_lfg_lock_list,
    },
    WorkaroundStep {
        label: "patch_auction_house_search_context_aliases",
        apply: patch_auction_house_search_context_aliases_from_env,
    },
    WorkaroundStep {
        label: "patch_auth_challenge_frame_parent",
        apply: patch_auth_challenge_frame_parent_from_env,
    },
    WorkaroundStep {
        label: "patch_settings_surface_defaults",
        apply: patch_settings_surface_defaults,
    },
    WorkaroundStep {
        label: "patch_settings_canvas_layout_visibility",
        apply: patch_settings_canvas_layout_visibility,
    },
    #[cfg(feature = "client-mists")]
    WorkaroundStep {
        label: "mists::post_load",
        apply: apply_mists_post_load,
    },
];

pub fn apply(env: &crate::lua_api::WowLuaEnv) {
    for step in POST_LOAD_WORKAROUNDS {
        log_step(env, step.label, || (step.apply)(env));
    }
}

pub(crate) fn apply_permanent_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    permanent::apply_bootstrap(lua)
}

pub(crate) fn apply_temporary_bootstrap(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    apply_temporary_state_bootstrap(lua)?;
    apply_temporary_namespace_bootstrap(lua, skip_chat_frame_placeholder)
}

pub(crate) fn update_adventureguide_for_screen(
    lua: &mut rilua::Lua,
    screen: crate::screen::ScreenKind,
) -> crate::Result<()> {
    temporary::adventure_journal_fallbacks::update_for_screen_mode(lua, screen)
}

pub(crate) fn update_player_location_for_screen(
    lua: &mut rilua::Lua,
    screen: crate::screen::ScreenKind,
) -> crate::Result<()> {
    temporary::player_location_defaults::update_for_screen_mode(lua, screen)
}

fn apply_temporary_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    use rilua::LuaApiMut;

    temporary::garrison_mission_lists::apply_bootstrap(lua)?;
    apply_runtime_state_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    apply_account_and_social_state_bootstrap(lua)?;
    apply_player_state_bootstrap(lua)?;
    apply_secure_and_store_state_bootstrap(lua)?;
    apply_unit_state_bootstrap(lua)?;
    temporary::uiparent_onupdate_worklists::apply_bootstrap(lua)?;
    temporary::forever_glue_display_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::video_options_state::apply_bootstrap(lua)?;
    // Replace the legacy shim's mission-list functions, not its combat-ally stub.
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    crate::c_api::c_garrison_mission_lists::register(lua.state_mut())?;
    Ok(())
}

fn apply_runtime_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::global_placeholder_tables::apply_bootstrap(lua)?;
    temporary::frame_helper_defaults::apply_bootstrap(lua)?;
    crate::c_api::c_event_scheduler::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::event_scheduler_state::apply_bootstrap(lua)?;
    temporary::combat_log_state::apply_bootstrap(lua)?;
    temporary::encounter_state::apply_bootstrap(lua)?;
    temporary::housing_catalog_state::apply_bootstrap(lua)?;
    temporary::housing_owned_house_requests::apply_bootstrap(lua)?;
    #[cfg(all(test, feature = "client-wowforever"))]
    temporary::forever_bank_capability_defaults::apply_bootstrap(lua)?;
    temporary::house_exterior_debug::apply_bootstrap(lua)?;
    temporary::map_runtime_state::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::perks_activities_state::apply_bootstrap(lua)?;
    temporary::ptr_bank_default::apply_bootstrap(lua)?;
    crate::c_api::private_aura_callbacks::apply_bootstrap(lua)?;
    temporary::private_aura_state::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::reputation_state::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::zone_story_default::apply_bootstrap(lua)?;
    Ok(())
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn apply_account_and_social_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::battle_net_account_defaults::apply_bootstrap(lua)?;
    temporary::social_queue_defaults::apply_bootstrap(lua)?;
    temporary::merchant_filter_state::apply_bootstrap(lua)
}

fn apply_player_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::player_spells_onload_backfill::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::possess_info_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_secure_and_store_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::restricted_actions_protected::apply_bootstrap(lua)?;
    temporary::secure_reference_defaults::apply_bootstrap(lua)?;
    temporary::secure_types_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::secure_transfer_state::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::store_glue_state::apply_bootstrap(lua)?;
    temporary::store_public_defaults::apply_bootstrap(lua)
}

fn apply_unit_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::unit_auras_state::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::unit_stagger_defaults::apply_bootstrap(lua)?;
    temporary::unit_threat_defaults::apply_bootstrap(lua)
}

fn apply_temporary_namespace_bootstrap(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    apply_core_temporary_namespace_bootstrap(lua, skip_chat_frame_placeholder)?;
    apply_feature_temporary_namespace_bootstrap(lua)
}

fn apply_core_temporary_namespace_bootstrap(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    apply_core_foundation_defaults(lua, skip_chat_frame_placeholder)?;
    apply_core_legacy_defaults(lua)?;
    Ok(())
}

fn apply_core_foundation_defaults(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    apply_core_foundation_frame_defaults(lua, skip_chat_frame_placeholder)?;
    apply_core_foundation_state_defaults(lua)?;
    apply_core_dispatcher_and_format_defaults(lua)
}

fn apply_core_foundation_frame_defaults(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    apply_core_foundation_addon_defaults(lua)?;
    apply_core_foundation_chat_defaults(lua, skip_chat_frame_placeholder)?;
    apply_core_foundation_journal_defaults(lua)?;
    apply_core_foundation_catalog_defaults(lua)?;
    apply_core_foundation_environment_defaults(lua)
}

fn apply_core_foundation_catalog_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::camera_tutorial_defaults::apply_bootstrap(lua)?;
    temporary::catalog_shop_inbound_globals::apply_bootstrap(lua)?;
    temporary::catalog_shop_product_card_defaults::apply_bootstrap(lua)?;
    temporary::character_create_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::class_trial_defaults::apply_bootstrap(lua)?;
    temporary::startup_namespace_defaults::apply_bootstrap(lua)?;
    temporary::social_service_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::world_service_defaults::apply_bootstrap(lua)?;
    temporary::click_bindings_defaults::apply_bootstrap(lua)?;
    temporary::client_info_defaults::apply_bootstrap(lua)?;
    temporary::collections_journal_namespace::apply_bootstrap(lua)?;
    temporary::color_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_foundation_environment_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_core_foundation_tracking_defaults(lua)?;
    temporary::debug_environment_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::difficulty_pvp_util_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::edit_mode_cache_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::equipment_set_lock_defaults::apply_bootstrap(lua)?;
    temporary::global_frame_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::gossip_poi_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::major_faction_display_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::map_group_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::merchant_raid_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::mythic_plus_cache_defaults::apply_bootstrap(lua)?;
    temporary::shared_character_services_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_foundation_chat_defaults(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    temporary::c_chat_info_defaults::apply_bootstrap(lua)?;
    temporary::character_services_defaults::apply_bootstrap(lua)?;
    temporary::chat_voice_button_surface::apply_bootstrap(lua)?;
    temporary::chat_window_defaults::apply_bootstrap(lua, skip_chat_frame_placeholder)
}

fn apply_core_foundation_tracking_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::contribution_collector_defaults::apply_bootstrap(lua)?;
    temporary::content_tracking_defaults::apply_bootstrap(lua)?;
    temporary::cooldown_viewer_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::configuration_warnings_defaults::apply_bootstrap(lua)?;
    temporary::container_default_shapes::apply_bootstrap(lua)?;
    temporary::container_portrait_texture::apply_bootstrap(lua)?;
    temporary::minimap_tracking_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::map_art_help_text_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::super_track_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_foundation_addon_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::addon_compartment_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::addons_beta_policy_defaults::apply_bootstrap(lua)?;
    temporary::auth_challenge_frame_parent::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::auto_complete_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::behavioral_messaging_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::black_market_defaults::apply_bootstrap(lua)?;
    temporary::calendar_defaults::apply_bootstrap(lua)
}

fn apply_core_foundation_journal_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::achievement_ui_access_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::achievement_search_preview::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::alert_frame_defaults::apply_bootstrap(lua)?;
    temporary::adventure_journal_fallbacks::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::perks_program_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::loot_journal_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_foundation_state_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::pet_battle_runtime_state::apply_bootstrap(lua)?;
    temporary::pet_battle_action_legality_defaults::apply_bootstrap(lua)?;
    temporary::settings_surface_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-retail",
        feature = "client-wowforever"
    )))]
    temporary::startup_service_capability_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_dispatcher_and_format_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    apply_dispatcher_and_date_defaults(lua)?;
    apply_format_and_game_defaults(lua)?;
    apply_inventory_and_spell_defaults(lua)
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn apply_dispatcher_and_date_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::dispatcher_callback_defaults::apply_bootstrap(lua)?;
    temporary::dispatcher_surface::apply_bootstrap(lua)?;
    temporary::date_and_time_defaults::apply_bootstrap(lua)
}

fn apply_format_and_game_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    if should_use_temporary_shared_xml_defaults() {
        temporary::dropdown_list_defaults::apply_bootstrap(lua)?;
    }
    temporary::formatting_utility_defaults::apply_bootstrap(lua)?;
    temporary::game_time_calendar_invites::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::gamepad_cursor_control_defaults::apply_bootstrap(lua)?;
    temporary::game_rules_namespace_fallback::apply_bootstrap(lua)?;
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-retail",
        feature = "client-wowforever"
    )))]
    temporary::startup_condition_capability_defaults::apply_bootstrap(lua)?;
    temporary::glue_character_select_defaults::apply_bootstrap(lua)?;
    temporary::guild_info_namespace_fallback::apply_bootstrap(lua)?;
    temporary::inert_global_defaults::apply_bootstrap(lua)?;
    temporary::patch_12_1_inert_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_inventory_and_spell_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::dye_color_defaults::apply_bootstrap(lua)?;
    temporary::inventory_query_defaults::apply_bootstrap(lua)?;
    #[cfg(feature = "client-wowforever")]
    temporary::forever_startup_capabilities::apply_bootstrap(lua)?;
    temporary::item_button_helper_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::item_targeting_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::item_upgrade_availability_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::spell_metadata_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::spell_static_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::spell_target_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_legacy_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::kiosk_namespace_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::level_link_spell_lock_state::apply_bootstrap(lua)?;
    temporary::lfg_legacy_defaults::apply_bootstrap(lua)?;
    temporary::legacy_action_bar_globals::apply_bootstrap(lua)?;
    temporary::legacy_container_globals::apply_bootstrap(lua)?;
    temporary::legacy_spell_globals::apply_bootstrap(lua)?;
    temporary::legacy_talent_skill_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::modified_click_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::performance_metric_defaults::apply_bootstrap(lua)?;
    temporary::script_bucket_throttle_limits::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::pool_constructor_defaults::apply_bootstrap(lua)?;
    temporary::misc_global_frame_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_feature_temporary_namespace_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_feature_tool_defaults(lua)?;
    apply_feature_model_defaults(lua)?;
    apply_feature_ui_defaults(lua)
}

fn apply_feature_tool_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::assisted_combat_manager_defaults::apply_bootstrap(lua)?;
    if should_use_temporary_shared_xml_defaults() {
        temporary::callback_registry_defaults::apply_bootstrap(lua)?;
    }
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::macro_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::navigation_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::object_api_request_load_callbacks::apply_bootstrap(lua)?;
    temporary::party_info_instance_abandon_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::party_info_static_defaults::apply_bootstrap(lua)?;
    temporary::ping_defaults::apply_bootstrap(lua)?;
    temporary::player_location_defaults::apply_bootstrap(lua)?;
    apply_feature_progression_defaults(lua)
}

fn apply_feature_progression_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::profession_specs_defaults::apply_bootstrap(lua)?;
    temporary::prototype_dialog_state::apply_bootstrap(lua)?;
    temporary::proxy_object_factories::apply_bootstrap(lua)?;
    temporary::pvp_talent_defaults::apply_bootstrap(lua)?;
    temporary::quest_objective_defaults::apply_bootstrap(lua)?;
    #[cfg(feature = "client-wrath")]
    temporary::quest_progress_requirements::apply_bootstrap(lua)?;
    #[cfg(not(feature = "client-wowforever"))]
    temporary::reincarnation_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::scenario_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::scripted_animation_effect_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::shared_xml_utility_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::spell_book_static_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_feature_model_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::sound_driver_defaults::apply_bootstrap(lua)?;
    temporary::static_popup_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::taxi_map_defaults::apply_bootstrap(lua)?;
    temporary::texture_file_data_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::tracking_namespace_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::transmog_sets_defaults::apply_bootstrap(lua)?;
    temporary::transmog_outfit_slot_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::trade_info_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_feature_ui_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    temporary::trade_skill_ui_fallbacks::apply_bootstrap(lua)?;
    temporary::transmog_util_defaults::apply_bootstrap(lua)?;
    temporary::campaign_covenant_defaults::apply_bootstrap(lua)?;
    temporary::ui_frame_manager_defaults::apply_bootstrap(lua)
}

pub fn close_startup_special_windows_before_first_frame(env: &crate::lua_api::WowLuaEnv) {
    temporary::startup_windows::close_before_first_frame(env);
}

pub(crate) fn sanitize_imported_wtf_addon_saved_variables(
    state: &mut rilua::vm::state::LuaState,
    addon_name: &str,
) {
    temporary::details_saved_variables::sanitize_imported_wtf_addon(state, addon_name);
}

pub(crate) fn apply_cpp_mixin_stubs_after_lua_file(env: &crate::lua_api::LoaderEnv<'_>) {
    let _ = temporary::cpp_mixin_stubs::patch_after_lua_file(env);
}

pub(crate) fn patch_callback_registry_defaults(env: &crate::lua_api::LoaderEnv<'_>) {
    if should_use_temporary_shared_xml_defaults() {
        let _ = temporary::callback_registry_defaults::patch_for_addon_load(env);
    }
}

fn should_use_temporary_shared_xml_defaults() -> bool {
    !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    )
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) fn patch_dispatcher_surface_for_addon_load(env: &crate::lua_api::LoaderEnv<'_>) {
    let _ = temporary::dispatcher_surface::patch_for_addon_load(env);
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
pub(crate) fn patch_achievement_search_preview_for_addon_load(env: &crate::lua_api::LoaderEnv<'_>) {
    let _ = temporary::achievement_search_preview::patch_for_addon_load(env);
}

pub(crate) fn patch_quest_objective_defaults_for_addon_load(env: &crate::lua_api::LoaderEnv<'_>) {
    temporary::quest_objective_defaults::patch_loader(env);
}

fn runtime_surface_patch_functions(folder_name: &str) -> Option<&'static [&'static str]> {
    Some(match folder_name {
        "Blizzard_CharacterSelectNavBar" => &["__wow_patch_character_select_nav_bar"],
        "Blizzard_UIParent"
        | "Blizzard_UIParent_Mainline"
        | "Blizzard_FrameXML"
        | "Blizzard_ChatFrameBase" => &["__wow_patch_uiparent_onupdate_worklists"],
        "Blizzard_MapCanvas"
        | "Blizzard_SharedMapDataProviders"
        | "Blizzard_WorldMap"
        | "Blizzard_BattlefieldMap" => {
            if crate::client_profile::ACTIVE.uses_native_map_canvas_pin_refresh() {
                &[]
            } else {
                &[
                    "__wow_patch_map_canvas_scroll_container_methods",
                    "__wow_patch_fog_of_war_pin_methods",
                ]
            }
        }
        _ => return None,
    })
}

/// Re-run exposed runtime-surface hooks after addon loads replace their targets.
pub(crate) fn patch_runtime_surface_for_addon_load(
    env: &crate::lua_api::LoaderEnv<'_>,
    folder_name: &str,
) {
    let Some(patch_functions) = runtime_surface_patch_functions(folder_name) else {
        return;
    };
    for patch_function in patch_functions {
        let _ = env.exec(&format!(
            r#"if type({patch_function}) == "function" then {patch_function}() end"#
        ));
    }
}

fn patch_edit_mode_manager(env: &crate::lua_api::WowLuaEnv) {
    crate::lua_api::workarounds_editmode::patch_edit_mode_manager(env);
}

fn init_edit_mode_layout(env: &crate::lua_api::WowLuaEnv) {
    crate::lua_api::workarounds_editmode::init_edit_mode_layout(env);
}

fn init_chat_type_colors(env: &crate::lua_api::WowLuaEnv) {
    crate::lua_api::chat_init::init_chat_type_colors(env);
}

fn patch_settings_surface_defaults(env: &crate::lua_api::WowLuaEnv) {
    temporary::settings_surface_defaults::patch(env);
}

fn patch_settings_canvas_layout_visibility(env: &crate::lua_api::WowLuaEnv) {
    temporary::settings_canvas_visibility::patch(env);
}

fn patch_housing_dashboard_preload_from_env(env: &crate::lua_api::WowLuaEnv) {
    patch_housing_dashboard_preload(&env.loader_env());
}

#[cfg(feature = "client-mists")]
fn apply_mists_post_load(env: &crate::lua_api::WowLuaEnv) {
    crate::mists::post_load::apply(env);
}

pub fn apply_post_event(env: &crate::lua_api::WowLuaEnv) {
    apply_post_event_bootstrap(env);
    patch_post_event_frame_layout(env);
    refresh_post_event_surfaces(env);
}

fn apply_post_event_bootstrap(env: &crate::lua_api::WowLuaEnv) {
    temporary::post_event_action_button_refresh::patch(env);
    crate::lua_api::workarounds_editmode::init_edit_mode_layout(env);
    crate::lua_api::workarounds_editmode::reapply_player_frame_anchor(env);
    crate::lua_api::chat_init::init_chat_type_colors(env);
    let screen = env.state().borrow().screen_kind;
    // Retail/PTR/Forever Login's GlueParent owns chat visibility. Preserve the
    // legacy profiles' existing post-event chat fixture outside that scope.
    let is_modeled_login = screen == crate::screen::ScreenKind::Login
        && crate::c_api::game_mode_display::modern_profile();
    if screen != crate::screen::ScreenKind::CharacterSelect && !is_modeled_login {
        crate::lua_api::chat_init::show_chat_frame(env);
    }
}

fn patch_post_event_frame_layout(env: &crate::lua_api::WowLuaEnv) {
    temporary::post_event_frame_layout::patch(env);
}

fn refresh_post_event_surfaces(env: &crate::lua_api::WowLuaEnv) {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    refresh_character_frame_surface(env);
    patch_chat_voice_button_surface(env);
    patch_objective_tracker_quest_header(env);
}

pub fn apply_for_runtime_addon_load(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    #[cfg(feature = "client-mists")]
    crate::mists::post_load::apply_for_runtime_addon_load(env, addon_name);
    patch_runtime_core_addon_surfaces(env, addon_name);
    patch_runtime_journal_addon_surfaces(env, addon_name);
    patch_runtime_feature_addon_surfaces(env, addon_name);
}

fn patch_runtime_core_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if matches!(
        addon_name,
        "Blizzard_ChatFrame"
            | "Blizzard_QuickJoin"
            | "Blizzard_Channels"
            | "Blizzard_VoiceToggleButton"
    ) {
        temporary::chat_voice_button_surface::patch_loader(env);
    }
    #[cfg(all(not(feature = "client-retail"), not(feature = "client-wowforever")))]
    if addon_name == "Blizzard_PagedContent" {
        temporary::paging_controls_page_text::patch_loader(env);
    }
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    if matches!(
        addon_name,
        "Blizzard_SharedTalentUI" | "Blizzard_PlayerSpells"
    ) {
        temporary::talent_edge_frame_level_sync::patch_loader(env);
    }
    if addon_name == "Blizzard_PlayerSpells" {
        temporary::pvp_talent_defaults::patch_loader(env);
    }
    if addon_name == "Blizzard_FrameXMLUtil" {
        temporary::quest_objective_defaults::patch_loader(env);
    }
    patch_runtime_map_addon_surfaces(env, addon_name);
}

fn patch_runtime_journal_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if addon_name == "Blizzard_Collections" {
        #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
        patch_toggle_collections_journal_for_runtime_addon_load(env);
        temporary::collections_journal_namespace::patch(env);
    }
    if addon_name == "Blizzard_AdventureMap" {
        ensure_adventure_map_frame_surface_for_runtime_addon_load(env);
    }
}

fn patch_runtime_feature_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    if matches!(addon_name, "Blizzard_ArtifactUI" | "Blizzard_Colors") {
        patch_item_quality_color_data_methods(env);
    }
    if addon_name == "Blizzard_ArtifactUI" {
        patch_artifact_ui_show_panel_guard(env);
    }
    if addon_name == "Blizzard_AuctionHouseUI" {
        patch_auction_house_runtime_surface(env);
    }
    if addon_name == "Blizzard_AuthChallengeUI" {
        patch_auth_challenge_frame_parent(env);
    }
    // Retail's Lua source and Rust surface already own the storefront setter.
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    if addon_name == "Blizzard_AccountStore" {
        let _ = patch_account_store_set_storefront(env);
    }
    if addon_name == "Blizzard_CatalogShop" {
        temporary::catalog_shop_product_card_defaults::patch_for_runtime_addon_load(env);
    }
    if addon_name == "Blizzard_DamageMeter" {
        patch_damage_meter_initial_scrollbox_extent(env);
    }
}

fn patch_auction_house_runtime_surface(env: &crate::lua_api::LoaderEnv<'_>) {
    patch_auction_house_search_context_aliases(env);
}

fn patch_runtime_map_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if addon_name == "Blizzard_MapCanvas"
        && !matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::WowForever
        )
    {
        let _ = temporary::map_canvas_scroll_container_legacy::patch(env);
    }
    if matches!(
        addon_name,
        "Blizzard_MapCanvas"
            | "Blizzard_SharedMapDataProviders"
            | "Blizzard_WorldMap"
            | "Blizzard_BattlefieldMap"
    ) {
        #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
        patch_fog_of_war_pin_mixin_for_runtime_addon_load(env);
        #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
        patch_map_exploration_pin_mixin_for_runtime_addon_load(env);
    }
}

pub fn apply_for_runtime_addon_preload(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if addon_name == "Blizzard_Collections" {
        temporary::collections_journal_namespace::patch(env);
    }
    if matches!(
        addon_name,
        "Blizzard_HousingDashboard" | "Blizzard_HousingHouseFinder"
    ) {
        patch_housing_dashboard_preload(env);
    }
}
#[cfg(test)]
mod tests {
    use super::temporary::settings_canvas_visibility::SETTINGS_CANVAS_LAYOUT_HIDE_LUA;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn runtime_surface_exposes_post_load_patch_globals() {
        // patch_runtime_surface_for_addon_load and the CreateFrame wrapper in
        // frame_helper_defaults.rs call these by global name from other
        // chunks; if the bootstrap keeps them local, the arms silently no-op.
        let env = WowLuaEnv::new().expect("env should initialize");
        for patch_fn in [
            "__wow_patch_character_select_nav_bar",
            "__wow_patch_uiparent_onupdate_worklists",
            "__wow_patch_fog_of_war_pin_methods",
        ] {
            let is_function: bool = env
                .eval(&format!(r#"return type({patch_fn}) == "function""#))
                .expect("patch global probe should run");
            assert!(is_function, "{patch_fn} should be a global function");
        }
    }

    #[test]
    fn settings_canvas_registration_hides_frame_until_displayed() {
        let env = WowLuaEnv::new().expect("env should initialize");
        env.exec(
            r#"
            SettingsLayoutMixin = { LayoutType = { Canvas = "Canvas" } }

            local categories = {}
            local layouts = {}

            SettingsPanel = {
                shown = false,
                currentLayout = nil,
                currentCategory = nil,
                GetAllCategories = function()
                    return categories
                end,
                GetLayout = function(_, category)
                    return layouts[category]
                end,
                IsShown = function(self)
                    return self.shown
                end,
                GetCurrentLayout = function(self)
                    return self.currentLayout
                end,
                GetCurrentCategory = function(self)
                    return self.currentCategory
                end,
            }

            Settings = {
                RegisterCanvasLayoutCategory = function(frame, name)
                    local category = { name = name }
                    local layout = {
                        frame = frame,
                        GetFrame = function(self)
                            return self.frame
                        end,
                        GetLayoutType = function()
                            return SettingsLayoutMixin.LayoutType.Canvas
                        end,
                    }
                    table.insert(categories, category)
                    layouts[category] = layout
                    return category, layout
                end,
                OpenToCategory = function(category)
                    SettingsPanel.shown = true
                    SettingsPanel.currentCategory = category
                    SettingsPanel.currentLayout = layouts[category]
                    return category
                end,
            }
            "#,
        )
        .expect("fake settings surface should install");

        env.exec(SETTINGS_CANVAS_LAYOUT_HIDE_LUA)
            .expect("settings canvas workaround should apply");

        let hidden_after_register: bool = env
            .eval(
                r#"
                local frame = CreateFrame("Frame", "SettingsCanvasLeakProbe")
                frame:Show()
                local category, layout = Settings.RegisterCanvasLayoutCategory(frame, "Probe")
                return not frame:IsShown()
                "#,
            )
            .expect("registration probe should run");

        assert!(
            hidden_after_register,
            "settings canvas frame should be hidden after registration"
        );

        let opened_canvas_visible_others_hidden: bool = env
            .eval(
                r#"
                local first = SettingsCanvasLeakProbe
                local firstCategory = SettingsPanel:GetAllCategories()[1]
                local second = CreateFrame("Frame", "SettingsSecondCanvasLeakProbe")
                second:Show()
                local secondCategory = Settings.RegisterCanvasLayoutCategory(second, "Second")

                Settings.OpenToCategory(firstCategory)
                local firstOpened = first:IsShown() and not second:IsShown()

                Settings.OpenToCategory(secondCategory)
                return firstOpened and (not first:IsShown()) and second:IsShown()
                "#,
            )
            .expect("open category probe should run");

        assert!(
            opened_canvas_visible_others_hidden,
            "opening a settings category should show only that category's canvas"
        );
    }
}

#[cfg(all(test, feature = "client-retail"))]
mod retail_token_tracker_ownership_tests {
    #[test]
    fn original_startup_owns_token_tracker_without_repair_registration() {
        assert!(
            super::POST_LOAD_WORKAROUNDS
                .iter()
                .all(|step| step.label != "patch_container_frame_token_tracker")
        );
    }
}
