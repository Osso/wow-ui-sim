//! Main register_globals function and core utilities.
//!
//! This module contains the main registration function that orchestrates
//! registering all WoW API globals, plus core Lua utilities like print,
//! type, ipairs, pairs, getmetatable, and setmetatable.

use super::super::SimState;
use super::super::env::WowLuaAppData;
use super::super::hot_literals::HotLiteralRegistry;
use super::super::methods::publish_frame_ref_cache_alias;
use crate::lua_api::methods::borrow_state;
use rilua::LuaApiMut;
use std::cell::RefCell;
use std::rc::Rc;

/// Pre-intern the Track 1 whitelist via `intern_string_static` and stash
/// the resulting [`HotLiteralHandles`] on the Lua app-data so later
/// consumers can fetch an already-interned handle without re-hashing.
/// Must run at the top of the bootstrap pass, before any other registrar
/// touches the string arena.
fn prewarm_hot_literal_registry(lua: &mut rilua::Lua) {
    let handles = HotLiteralRegistry::install(lua.state_mut());
    let app_data = lua
        .state_mut()
        .app_data_mut::<WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app_data.hot_literals = Some(handles);
}

/// Register the live rilua global surface.
///
/// This native registrar owns the split-module wiring so `env_init` can use
/// one entry point for the current global surface again.
pub fn register_globals(lua: &mut rilua::Lua, state: Rc<RefCell<SimState>>) -> crate::Result<()> {
    let screen_kind = state.borrow().screen_kind;
    register_globals_for_screen(lua, screen_kind)
}

pub fn register_globals_for_screen(
    lua: &mut rilua::Lua,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    // Bootstrap allocates monotonically — frames/globals/metatables/bytecode
    // stay live through startup. Pause the collector so the mark phase
    // doesn't walk the growing `_G` and frame trees on every threshold
    // trigger. Caller must match with full_gc() + gc_restart() once
    // bootstrap (and, in the binary, addon loading) completes.
    lua.gc_stop();
    register_bootstrap_globals(lua, screen_kind)?;
    register_frame_globals(lua)?;
    register_tail_globals(lua)?;
    // Keep the old debug/test alias available. The cache itself must remain
    // traversable because addon code can attach Lua functions/tables to
    // frame refs via Mixin or direct field assignment.
    publish_frame_ref_cache_alias(lua.state_mut());
    Ok(())
}

fn register_bootstrap_globals(
    lua: &mut rilua::Lua,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    prewarm_hot_literal_registry(lua);
    register_bootstrap_time_globals(lua)?;
    register_bootstrap_client_globals(lua, screen_kind)?;
    register_bootstrap_runtime_globals(lua)?;
    #[cfg(feature = "retail-12-0-5")]
    register_bootstrap_unit_aura_apis(lua)?;
    register_bootstrap_shared_apis(lua)?;
    if crate::client_profile::ACTIVE.has_classic_glue() {
        super::real::classic_cinematic::register_all(lua)?;
    }
    Ok(())
}

fn register_bootstrap_time_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetTime", get_time)?;
    LuaApiMut::register_function(lua, "GetTimePreciseSec", get_time)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "GetSessionTime", get_time)?;
    LuaApiMut::register_function(lua, "GetServerTime", get_server_time)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "GetRaidDifficultyID", get_raid_difficulty_id)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(
        lua,
        "GetLegacyRaidDifficultyID",
        get_legacy_raid_difficulty_id,
    )?;
    LuaApiMut::register_function(lua, "GetTickTime", get_tick_time)?;
    Ok(())
}

fn register_bootstrap_client_globals(
    lua: &mut rilua::Lua,
    screen_kind: crate::screen::ScreenKind,
) -> crate::Result<()> {
    super::strings::register_all_ui_strings_for_screen(lua, screen_kind)?;
    super::real::build_info::register(lua)?;
    super::real::client_info::register_all(lua)?;
    #[cfg(any(modern_retail_api, classic_client_api))]
    crate::lua_api::workarounds::permanent::absent_client_services::register(lua)?;
    super::real::arena_season::register(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::expansion_display::register(lua)?;
    super::real::global_text::register_all(lua)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    super::real::instance_legacy::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::difficulty_selection::register_all(lua)?;
    #[cfg(classic_client_api)]
    super::real::unit_observations::register_all(lua)?;
    super::real::spell_confirmation_prompts::register_all(lua)?;
    super::real::chat_type_index::register_all(lua)?;
    Ok(())
}

fn register_bootstrap_runtime_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::security::register_all(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::camera_fov_defaults::register_all(lua)?;
    super::real::source_location::register_all(lua)?;
    super::keybindings::register_all(lua)?;
    super::real::run_binding::register_all(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_difficulty_catalog(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::debug_environment::register_all(lua)?;
    super::permanent_shims::register_all(lua.state_mut());
    super::action_bar_api::register_all(lua)?;
    LuaApiMut::register_function(lua, "UpdateUIParentPosition", update_ui_parent_position)?;
    // Must run after stubs so fixture aura data overrides stub_nil registrations.
    super::auras::register_all(lua.state_mut());
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_difficulty_catalog(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "retail-12-1-5")]
    super::real::difficulty_info::register_all(lua)?;
    #[cfg(feature = "client-wowforever")]
    super::real::forever_difficulty_info::register_all(lua)?;
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn register_bootstrap_unit_aura_apis(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_unit_aura_index_queries::register(lua.state_mut())?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_unit_aura_slot_query::register(lua.state_mut())?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_unit_aura_slot_enumeration::register(lua.state_mut())?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_unit_aura_dispel_color::register(lua.state_mut())?;
    Ok(())
}

#[cfg(feature = "unit-aura-queries")]
fn register_bootstrap_unit_aura_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    crate::c_api::c_unit_aura_display_count::register(lua.state_mut())?;
    crate::c_api::c_unit_aura_spell_queries::register(lua.state_mut())?;
    crate::c_api::c_unit_aura_cooldown_spells::register(lua.state_mut())?;
    crate::c_api::c_unit_aura_altered_form::register(lua.state_mut())?;
    crate::c_api::c_unit_aura_filter_query::register(lua.state_mut())?;
    Ok(())
}

fn register_bootstrap_shared_apis(lua: &mut rilua::Lua) -> crate::Result<()> {
    // The Forever, Mists, Era and Anniversary VoiceChatDocumentation.lua files declare
    // these with the retail arguments; Wrath 3.3.5 has no C_VoiceChat.
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    crate::c_api::c_voice_chat_speak::register(lua.state_mut())?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::c_voice_chat_speak::register_combat_audio_alert(lua.state_mut())?;
    crate::c_api::c_achievement_telemetry::register(lua.state_mut())?;
    crate::c_api::c_social_contract_glue::register(lua.state_mut())?;
    #[cfg(feature = "maw-power-model")]
    crate::c_api::c_spell_maw_powers::register(lua.state_mut())?;
    crate::c_api::c_unit_aura_classification::register(lua.state_mut())?;
    #[cfg(feature = "unit-aura-queries")]
    register_bootstrap_unit_aura_queries(lua)?;
    #[cfg(classic_client_api)]
    crate::c_api::c_unit_aura_altered_form::register(lua.state_mut())?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::aura_duration::register(lua.state_mut())?;
    crate::c_api::private_aura_anchors::register(lua.state_mut())?;
    #[cfg(feature = "aura-instance-enumeration")]
    crate::c_api::c_unit_auras::register(lua.state_mut())?;
    crate::c_api::aura_cancellation::register(lua.state_mut())?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    crate::c_api::private_aura_sounds::register(lua.state_mut())?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::configuration_warnings::register_all(lua)?;
    Ok(())
}

fn register_frame_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_frame_foundation_globals(lua)?;
    register_frame_context_globals(lua)?;
    Ok(())
}

fn register_frame_foundation_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    super::real::glue_feature_status::register_all(lua)?;
    super::real::ambiguate::register_all(lua)?;
    super::create_frame::register_all(lua)?;
    super::font_strings_collection::register_all(lua)?;
    super::utility_system_spell::register_all(lua)?;
    super::real::frame_level_helpers::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    {
        LuaApiMut::register_function(
            lua,
            "RegisterEventCallback",
            super::real::event_callbacks::register_event_callback,
        )?;
        LuaApiMut::register_function(
            lua,
            "UnregisterEventCallback",
            super::real::event_callbacks::unregister_event_callback,
        )?;
        LuaApiMut::register_function(
            lua,
            "RegisterUnitEventCallback",
            super::real::event_callbacks::register_unit_event_callback,
        )?;
        LuaApiMut::register_function(
            lua,
            "UnregisterUnitEventCallback",
            super::real::event_callbacks::unregister_unit_event_callback,
        )?;
    }
    super::real::utf8_case::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::math_extensions::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::table_extensions::register_all(lua)?;
    // Forever 70707 publishes the Retail table/string extensions with the same signatures (see
    // the api-gaps-1 report).
    // The Classic clients document freeze and isfrozen in LuaTableUtilDocumentation.lua.
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    super::real::table_freeze::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::table_remove_multi::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::string_edit_distance::register(lua)?;
    #[cfg(modern_retail_api)]
    super::real::string_extensions::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::break_up_large_numbers::register_all(lua)?;
    super::real::net_stats::register_all(lua)?;
    // Added in 7.0.3; every client except Wrath documents it.
    #[cfg(not(feature = "client-wrath"))]
    super::real::file_ids::register_all(lua)?;
    super::real::game_clock::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::war_games::register(lua)?;
    #[cfg(modern_retail_api)]
    super::real::script_bucket_limits::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::world_presence::register_all(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::quest_objective_info::register_all(lua)?;
    super::real::bnet_blocked_list::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::bnet_friend_index::register_all(lua)?;
    super::real::template_queries::register_all(lua)?;
    LuaApiMut::register_function(
        lua,
        "ConsoleGetAllCommands",
        crate::c_api::c_console::get_all_commands,
    )?;
    super::store_frame::register_all(lua)?;
    Ok(())
}

fn register_frame_context_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::system_events::register_all(lua)?;
    register_unit_context(lua)?;
    register_unit_details(lua)?;
    register_input_and_location(lua)?;
    register_interaction_and_merchant_actions(lua)?;
    register_merchant_and_guild_context(lua)?;
    register_world_context(lua)?;
    Ok(())
}

fn register_unit_context(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::unit_probes::register_all(lua)?;
    super::real::combo_points::register_all(lua)?;
    super::real::unit_interaction::register_all(lua)?;
    super::real::portraits::register(lua)?;
    super::real::unit_roles_assignment::register_all(lua)?;
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    super::real::unit_spell_target_name::register_all(lua)?;
    super::real::unit_speed::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::unit_stagger::register_all(lua)?;
    #[cfg(feature = "charged-power-points")]
    super::real::unit_charged_power_points::register_all(lua)?;
    Ok(())
}

fn register_unit_details(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::unit_power_display_mod::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::preferred_interact::register_all(lua)?;
    super::unit_misc::register_all(lua)?;
    #[cfg(feature = "aura-containers")]
    super::real::unit_relationships::register_all(lua)?;
    // 12.1.0 removed the global; C_PaperDollInfo.GetInventorySlotInfo replaces it.
    #[cfg(not(feature = "retail-12-1-0"))]
    super::inventory_slot::register_all(lua)?;
    Ok(())
}

fn register_input_and_location(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::zone_text::register_all(lua)?;
    super::real::modifier_keys::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::input_interface::register_all(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::player_facing::register_all(lua)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::real::recent_allies_location::register_all(lua)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::real::neighborhood_invites::register_all(lua)?;
    Ok(())
}

fn register_interaction_and_merchant_actions(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::guild_invites::register_all(lua)?;
    #[cfg(community_api)]
    super::real::guild_rewards::register(lua)?;
    super::real::guild_membership::register_all(lua)?;
    super::real::death_release::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::neutral_faction::register(lua)?;
    super::real::companions::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::merchant_repair::register_all(lua)?;
    #[cfg(classic_client_api)]
    super::real::game_message_info::register(lua)?;
    super::real::player_actions::register_all(lua)?;
    super::real::vehicle_seats::register_all(lua)?;
    super::real::lfd_lock_requests::register_all(lua)?;
    register_lfd_deserter(lua)?;
    #[cfg(feature = "interaction-dialogs")]
    super::real::interaction_dialogs::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::quest_giver_requests::register_all(lua)?;
    super::real::player_requests::register_all(lua)?;
    super::real::merchant_purchases::register_all(lua)?;
    #[cfg(classic_client_api)]
    super::real::classic_merchant::register_all(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::session_logging::register_all(lua)?;
    super::real::merchant_buyback::register_all(lua)?;
    Ok(())
}

fn register_lfd_deserter(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Wrath
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::real::lfd_deserter::register(lua)?;
    }
    Ok(())
}

fn register_merchant_and_guild_context(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::real::merchant_affordability::register_all(lua)?;
    super::real::merchant_filter::register_all(lua)?;
    super::real::merchant_item_link::register_all(lua)?;
    super::real::inventory_candidates::register_all(lua)?;
    super::real::guild_logo::register_all(lua)?;
    super::guild_control::register_all(lua)?;
    Ok(())
}

fn register_world_context(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::targeting_verbs::register_all(lua)?;
    #[cfg(feature = "raid-target-removal")]
    super::real::raid_targets::register_all(lua)?;
    crate::c_api::c_game_rules::register_all(lua)?;
    super::guild_info::register_all(lua)?;
    super::housing::register_all(lua)?;
    super::transmog_outfit_info::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::pet_battles::register_all(lua)?;
    crate::c_api::c_photo_sharing::register_all(lua)?;
    super::wowlabs::register_all(lua)?;
    super::adventure_map::register_all(lua)?;
    Ok(())
}

fn register_tail_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::world_loot_object::register_global(lua)?;
    register_core_surfaces(lua)?;
    register_action_verbs(lua)?;
    register_state_probes(lua)?;
    register_compat_and_admin(lua)?;
    super::super::timer_layout::register_all(lua)?;
    Ok(())
}

fn register_core_surfaces(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::lfg_list::register_all(lua)?;
    super::real::locale_info::register_all(lua)?;
    super::missing_surface::register_all(lua)?;
    #[cfg(feature = "retail-12-1-5")]
    super::real::specialization_system::register(lua)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::pvp_talent_info::register(lua)?;
    #[cfg(any(feature = "client-wowforever", vanilla_client_api))]
    crate::c_api::specialization_system::register(lua)?;
    #[cfg(feature = "retail-12-1-5")]
    super::real::glue_state::register(lua.state_mut())?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::glue_state::register_undelete(lua.state_mut())?;
    #[cfg(modern_retail_api)]
    super::real::glue_state::register_groups(lua.state_mut())?;
    super::real::achievement_eligibility::register(lua)?;
    super::real::achievement_ui_access::register(lua)?;
    crate::c_api::encoding_util::register(lua.state_mut())?;
    register_quest_surfaces(lua)?;
    super::lua_duration_object::register_lua_duration_object(lua)?;
    Ok(())
}

fn register_quest_surfaces(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::quest_surface::register_all(lua)?;
    super::real::classic_quest_rewards::register_all(lua)?;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    super::real::quest_reward_reads::register_all(lua)?;
    super::real::quest_reward_values::register_all(lua)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    super::real::quest_faction_group::register_all(lua)?;
    crate::c_api::c_quest_info_system::register(lua.state_mut())?;
    crate::c_api::quest_reward_currencies::register(lua.state_mut())?;
    crate::c_api::quest_reward_spells::register(lua.state_mut())?;
    super::missing_surface::register_quest_log_overrides(lua)?;
    crate::c_api::c_quest_log::register_info_queries(lua.state_mut())?;
    Ok(())
}

fn register_action_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_action_and_item_verbs(lua)?;
    register_social_and_world_verbs(lua)?;
    register_ui_action_verbs(lua)?;
    Ok(())
}

fn register_action_and_item_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::combat_verbs::register_all(lua)?;
    super::inventory_verbs::register_all(lua)?;
    super::real::item_dialogs::register(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    rilua::LuaApiMut::register_function(
        lua,
        "FlyoutHasSpell",
        crate::c_api::c_spell_book::flyout_has_spell,
    )?;
    super::mail_verbs::register_all(lua)?;
    Ok(())
}

fn register_social_and_world_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::group_verbs::register_all(lua)?;
    super::guild_verbs::register_all(lua)?;
    #[cfg(modern_retail_api)]
    {
        super::real::guild_old_queries::register(lua)?;
        super::real::group_finder_old_queries::register(lua)?;
        super::real::loot_and_trade_old_queries::register(lua)?;
        super::real::chat_old_commands::register(lua)?;
        super::real::player_old_queries::register(lua)?;
        LuaApiMut::register_function(
            lua,
            "SetupFullscreenScale",
            crate::lua_api::frame::methods::core_state::scale::setup_fullscreen_scale,
        )?;
        super::missing_surface::achievement_info::latest_lists::register(lua)?;
        super::real::raid_profiles::register(lua)?;
    }
    super::quest_verbs::register_all(lua)?;
    super::close_frames::register_all(lua)?;
    super::battlefield_verbs::register_all(lua)?;
    super::channel_verbs::register_all(lua)?;
    super::spell_macro_verbs::register_all(lua)?;
    super::real::macro_getters::register(lua)?;
    super::chat_window_verbs::register_all(lua)?;
    super::offer_verbs::register_all(lua)?;
    super::trade_verbs::register_all(lua)?;
    super::movement_verbs::register_all(lua)?;
    Ok(())
}

fn register_ui_action_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::panel_toggle_verbs::register_all(lua)?;
    super::voice_chat_verbs::register_all(lua)?;
    super::message_verbs::register_all(lua)?;
    super::chat_frame_util::register_all(lua)?;
    super::set_cvar_verb::register_all(lua)?;
    super::ui_visibility::register_all(lua)?;
    super::real::session_exit::register_all(lua)?;
    Ok(())
}

fn register_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_actor_state_probes(lua)?;
    register_action_state_probes(lua)?;
    register_progression_state_probes(lua)?;
    register_world_state_probes(lua)?;
    register_social_state_probes(lua)?;
    Ok(())
}

fn register_actor_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::real::combat_probes::register_all(lua)?;
    super::spell_state_probes::register_all(lua)?;
    #[cfg(not(modern_retail_api))]
    super::real::legacy_spell_class::register_all(lua)?;
    super::pvp_probes::register_all(lua)?;
    super::real::player_probes::register_all(lua)?;
    super::real::player_identity::register_all(lua)?;
    super::real::player_languages::register_all(lua)?;
    super::unit_stats::register_all(lua)?;
    super::real::combat_stats::register_all(lua)?;
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    super::real::classic_inventory_candidates::register_all(lua)?;
    super::real::wrath_relic_slot::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::forever_stat_contributions::register_all(lua)?;
    super::real::pet_stats::register_all(lua)?;
    super::cooldown_probes::register_all(lua)?;
    Ok(())
}

fn register_action_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::inventory_probes::register_all(lua)?;
    super::inventory_counts::register_all(lua)?;
    super::real::action_highlights::register_all(lua)?;
    super::real::shapeshift::register_all(lua)?;
    super::real::pet_bar::register_all(lua)?;
    super::real::spell_autocast::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::spell_base_cooldown::register_all(lua)?;
    crate::c_api::pet_orders::register_all(lua)?;
    super::real::vehicle_possession::register_all(lua)?;
    super::real::glyph_state::register_all(lua)?;
    super::real::action_bar_state::register_all(lua)?;
    Ok(())
}

fn register_progression_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::real::legacy_tutorials::register_all(lua)?;
    #[cfg(any(feature = "client-wrath", modern_retail_api))]
    super::real::gaming_mouse::register_all(lua)?;
    #[cfg(modern_retail_api)]
    super::real::loot_and_quest_notices::register_all(lua)?;
    super::real::legacy_guild_roster::register_all(lua)?;
    super::real::group_loot::register_all(lua)?;
    super::real::wand_equipped::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::name_declension::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::survey_cases::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::real::exception_report::register_all(lua)?;
    #[cfg(modern_retail_api)]
    crate::c_api::legacy_talent_tiers::register(lua)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        crate::lua_api::workarounds::register_classic_startup_defaults(lua)?;
    }
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    crate::lua_api::workarounds::register_unit_modifier_defaults(lua)?;
    super::real::xp_honor_rest::register_all(lua)?;
    #[cfg(not(feature = "retail-12-0-0"))]
    super::real::spell_tabs::register_all(lua)?;
    super::battlefield_lfg_probes::register_all(lua)?;
    super::real::loot_method::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    super::real::recruit_a_friend::register_all(lua)?;
    Ok(())
}

fn register_world_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::real::mouse_probes::register_all(lua)?;
    register_plain_host_globals(lua)?;
    #[cfg(feature = "simulated-mouse-input")]
    super::real::simulate_mouse::register_all(lua)?;
    super::movement_probes::register_all(lua)?;
    super::faction_probes::register_all(lua)?;
    super::real::gossip_probes::register_all(lua)?;
    super::torghast::register_all(lua)?;
    super::instance_info::register_all(lua)?;
    super::state_backed_queries::register_all(lua)?;
    super::archaeology::register_all(lua)?;
    Ok(())
}

fn register_plain_host_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let modern_plain_globals = ACTIVE.shares_retail_12_api();
    let classic_markers = matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary);
    super::real::window_mode::register(lua)?;
    #[cfg(feature = "client-wowforever")]
    super::real::unit_spell_target_name::register_all(lua)?;
    if modern_plain_globals || classic_markers {
        super::real::publication_12_0_0::register_raid_marker_capability(lua)?;
    }
    if classic_markers {
        super::real::publication_12_0_0::register_classic_marker_state(lua)?;
    }
    if ACTIVE.shares_retail_12_api() {
        super::real::publication_12_0_0::register_world_marker_state(lua)?;
    }
    if modern_plain_globals {
        super::real::publication_12_0_0::register_all(lua)?;
        super::real::publication_unit_12_0_0::register_all(lua)?;
    }
    Ok(())
}

fn register_social_state_probes(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::social_probes::register_all(lua)?;
    super::guild_probes::register_all(lua)?;
    super::mail_probes::register_all(lua)?;
    super::real::voice_chat_probes::register_all(lua)?;
    Ok(())
}

fn register_compat_and_admin(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::compat_overrides::register_all(lua)?;
    super::real::fast_string_sub::register(lua)?;
    if !crate::client_profile::is_active_retail_12_1_5() {
        super::real::bit_library::register_all(lua)?;
    }
    register_bank_stable_and_auction_globals(lua)?;
    super::debug_api::register_all(lua)?;
    super::admin::register_all(lua)?;
    register_client_model_globals(lua)
}

fn register_bank_stable_and_auction_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::bank_storage_verbs::register_guild_tabard_files(lua)?;
    #[cfg(any(community_api, feature = "client-wrath"))]
    super::bank_storage_verbs::register_guild_bank_globals(lua)?;
    #[cfg(classic_client_api)]
    super::real::classic_pet_stable::register(lua)?;
    super::real::legacy_auction::register_all(lua)?;
    Ok(())
}

fn register_client_model_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-wrath")]
    super::real::wrath_startup_queries::register_all(lua)?;
    #[cfg(feature = "client-mists")]
    super::real::tracked_achievements::register_all(lua)?;
    super::real::classic_bank::register_all(lua)?;
    super::real::classic_keyring::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    super::real::wrath_containers::register_all(lua)?;
    #[cfg(feature = "client-wrath")]
    super::real::wrath_globals::register_all(lua)?;
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    super::real::legacy_reputation::register_all(lua)?;
    Ok(())
}

fn update_ui_parent_position(_state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    Ok(0)
}

fn get_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let elapsed = {
        let sim = borrow_state(state)?;
        sim.clock_elapsed().as_secs_f64()
    };
    state.push(rilua::Val::Num(elapsed));
    Ok(1)
}

fn get_server_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(crate::server_time::server_time_seconds()));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_raid_difficulty_id(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let difficulty_id = {
        let sim = borrow_state(state)?;
        let selected = sim.world.selected_raid_difficulty;
        match selected.unwrap_or(sim.world.instance_difficulty) {
            id if id > 0 => id,
            _ => 14,
        }
    };
    state.push(rilua::Val::Num(f64::from(difficulty_id)));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_legacy_raid_difficulty_id(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    let id = borrow_state(state)?
        .world
        .selected_legacy_raid_difficulty
        .unwrap_or(3);
    state.push(rilua::Val::Num(f64::from(id)));
    Ok(1)
}

fn get_tick_time(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    state.push(rilua::Val::Num(1.0 / 60.0));
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::register_globals;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn register_globals_is_idempotent_and_keeps_core_surface_live() {
        let env = WowLuaEnv::new().expect("failed to create Lua environment");
        {
            let mut lua = env.rilua_mut();
            register_globals(&mut lua, env.state().clone()).expect("failed to re-register globals");
        }

        let result: (bool, bool, bool, bool) = env
            .eval(
                r#"
                return type(CreateFrame) == "function",
                       type(strsplit) == "function",
                       type(C_Timer) == "table",
                       type(OKAY) == "string"
                "#,
            )
            .expect("failed to probe globals");

        assert!(result.0, "CreateFrame should remain registered");
        assert!(result.1, "strsplit should remain registered");
        assert!(result.2, "C_Timer should remain registered");
        assert!(result.3, "UI strings should remain registered");
    }

    #[test]
    #[cfg(all(feature = "profile-retail", feature = "retail-12-1-0"))]
    fn live_retail_12_1_global_strings_match_probe() {
        const PRESENT: &[(&str, &str)] = &[
            (
                "BLIZZARD_STORE_VAS_ERROR_BOOST_THROTTLE",
                "Maximum number of character boosts reached for the day. Please try again tomorrow.",
            ),
            (
                "HOUSING_FIXTURE_ATTACHED_DECOR_CONFIRMATION",
                "This change will affect Decor currently attached to your house.\n\nWould you prefer to put the attached Decor into storage or leave it detached?",
            ),
            (
                "HOUSING_FIXTURE_ATTACHED_DECOR_CONFIRMATION_DETACH",
                "Detach",
            ),
            ("HOUSING_FIXTURE_ATTACHED_DECOR_CONFIRMATION_STORE", "Store"),
            (
                "HUD_EDIT_MODE_PERSONAL_RESOURCE_DISPLAY_DISABLED_TOOLTIP",
                "Displays health, power, and class resources. The Personal Resource Display is currently disabled. Enable it in: Combat>Personal Resource Display",
            ),
            (
                "HUD_EDIT_MODE_SETTING_DAMAGE_METER_VISIBILITY_IN_GROUP",
                "In Group",
            ),
            (
                "HUD_EDIT_MODE_SETTING_ENCOUNTER_EVENTS_TOOLTIPS_NONE",
                "None",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_BAR_WIDTH",
                "Bar Width",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HEALTH_BAR_HEIGHT",
                "Health Bar Height",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HIDE_ALT_POWER_BAR",
                "Hide Alternate Power Bar",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HIDE_CLASS_INFO",
                "Hide Class Resources",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HIDE_CLASS_INFO_ON_PLAYER_FRAME",
                "Hide Class Resources On Player Frame",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HIDE_HEALTH_BAR",
                "Hide Health Bar",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_HIDE_POWER_BAR",
                "Hide Power Bar",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_OPACITY",
                "Opacity",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_PADDING",
                "Padding",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_POWER_BAR_HEIGHT",
                "Power Bar Height",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_SHOW_BAR_TEXT",
                "Show Bar Text",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_SIZE",
                "Size",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_VISIBLE_SETTING",
                "Visibility",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_VISIBLE_SETTING_ALWAYS",
                "Always",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_VISIBLE_SETTING_HIDDEN",
                "Hidden",
            ),
            (
                "HUD_EDIT_MODE_SETTING_PERSONAL_RESOURCE_DISPLAY_VISIBLE_SETTING_IN_COMBAT",
                "In Combat",
            ),
            ("HUD_EDIT_MODE_SETTING_STATUS_TACKING_BAR_SIZE", "Size"),
            (
                "HUD_EDIT_MODE_SETTING_UNIT_FRAME_BIGDEFENSIVE_AURA_ICON_SIZE",
                "Big Defensive Size",
            ),
            ("HUD_EDIT_MODE_TOTEM_ACTION_BAR_LABEL", "Totem Bar"),
            ("MIDNIGHT_LANDING_PAGE_TITLE", "Omnium Folio"),
            (
                "MIDNIGHT_LANDING_PAGE_TOOLTIP",
                "Contains important information on Midnight features and powers.",
            ),
            (
                "PLAYER_DIFFICULTY_MYTHIC_FLEXIBLE",
                "Mythic (Flexible Raiding)",
            ),
            ("QUEST_HUB_TOOLTIP_TRAVEL_HEADER", "Travel"),
            ("WORLD_TIER_HEROIC", "Heroic"),
            ("WORLD_TIER_MYTHIC", "Mythic"),
        ];
        const ABSENT: &[&str] = &[
            "BLOCK_REDUCED",
            "CONFIRM_TALENT_WIPE",
            "EDIT_MODE_OVERRIDE_LAYOUTS",
            "EDIT_MODE_OVERRIDE_LAYOUT_MAP",
            "LOCALE_koKR",
            "LOCALE_ruRU",
            "LOCALE_zhCN",
            "LOCALE_zhTW",
            "NEWBIE_TOOLTIP_COMMUNITIESTAB",
            "OK",
            "SLASH_TEXTTOSPEECH_HELP_GUILD_ANNOUNCE",
            "WOWHACK_ACCOUNT_STORE_TITLE",
        ];

        let env = WowLuaEnv::new().expect("failed to create Lua environment");
        let read_global = |name: &str| -> (String, String) {
            env.eval(&format!(
                r#"
                local value = rawget(_G, {name:?})
                return type(value), type(value) == "string" and value or tostring(value)
                "#
            ))
            .unwrap_or_else(|error| panic!("failed to read global {name}: {error}"))
        };

        for &(name, expected) in PRESENT {
            let (actual_type, actual_value) = read_global(name);
            assert_eq!(
                actual_type, "string",
                "global {name}: expected string {expected:?}, actual type {actual_type:?} value {actual_value:?}"
            );
            assert_eq!(
                actual_value, expected,
                "global {name}: expected {expected:?}, actual {actual_value:?}"
            );
        }

        for &name in ABSENT {
            let (actual_type, actual_value) = read_global(name);
            assert_eq!(
                actual_type, "nil",
                "global {name}: expected nil, actual type {actual_type:?} value {actual_value:?}"
            );
        }
    }

    #[test]
    fn get_server_time_returns_unix_seconds_for_addon_date_calls() {
        let env = WowLuaEnv::new().expect("failed to create Lua environment");

        let result: (String, bool) = env
            .eval(
                r#"
                local now = GetServerTime()
                return type(now), date("*t", now).year >= 2024
                "#,
            )
            .expect("GetServerTime should be date-compatible");

        assert_eq!(result.0, "number");
        assert!(result.1, "GetServerTime should return current Unix seconds");
    }
}
