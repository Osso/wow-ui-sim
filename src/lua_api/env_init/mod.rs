//! Initialization helpers for the WoW Lua environment.
//!
//! Standalone functions extracted from `env.rs` that are called during
//! `WowLuaEnv::new()` and from event/script dispatch paths.

use sim_system::lua_api::env_init::enable_taint_and_wrap_loadstring;
use sim_system::lua_api::env_init::finalize_lua_bootstrap;
use sim_system::lua_api::env_init::forceinsecure;
#[cfg(test)]
use sim_system::lua_api::env_init::global_slots_disabled_from_env;
#[cfg(test)]
use sim_system::lua_api::env_init::install_global_slots_from_env;
use sim_system::lua_api::env_init::publish_unknown_bootstrap_globals;
use sim_system::lua_api::env_init::remove_host_libraries;
use sim_system::lua_api::env_init::remove_non_native_base_names;
use sim_system::lua_api::env_init::remove_wrath_sandbox_globals;
pub(crate) use sim_system::lua_api::env_init::sync_string_metatable_to_global_string;
pub(crate) use sim_system::lua_api::env_init::trace_debug_getter_values;
mod api_surface_wrapper;
mod bootstrap;
mod enums;
mod frames;
mod hooked_function;
mod registry;

use std::cell::RefCell;
use std::rc::Rc;

use super::hot_literals::DEBUG_TABLE_KEY;
use super::methods::registry_set;
use super::state::SimState;
use crate::lua_api::workarounds::{
    copy_globals_into_secureenv_without_publication_evidence,
    copy_legacy_unit_globals_to_secureenv, publish_forever_verified_unit_globals,
};
use crate::screen::ScreenKind;
use rilua::LuaApiMut;
use rilua::Val;

// Re-export public-within-crate symbols that env.rs and globals/ import.
pub(crate) use enums::publish_enums_for_screen;
pub(crate) use frames::init_builtin_frames;

/// Initialize the primary rilua state: seed registries, globals, frame methods, and taint.
pub(super) fn init_lua_state(
    lua: &mut rilua::Lua,
    state: Rc<RefCell<SimState>>,
    bootstrap_screen: crate::screen::ScreenKind,
) -> crate::Result<()> {
    trace_debug_getter_values(lua, "init_entry");
    remove_non_native_base_names(lua)?;
    initialize_bootstrap_registry_and_secure_base(lua, &state)?;
    initialize_secure_environment_core(lua)?;
    // register_globals calls gc_stop at its entry; finalize_bootstrap_gc
    // below restores the collector once bootstrap is complete. Between
    // those two points the mark phase is paused.
    trace_debug_getter_values(lua, "before_globals_register");
    super::globals::register::register_globals_for_screen(lua, bootstrap_screen)?;
    trace_debug_getter_values(lua, "after_globals_register");
    register_runtime_surface_bootstrap(lua)?;
    register_permanent_bootstrap(lua)?;
    register_temporary_bootstrap(lua)?;
    register_runtime_api_functions(lua)?;
    register_profile_bootstrap_with_progress_globals(lua)?;
    // All before the secureenv snapshot, which copies `Enum`.
    enums::publish_documented_enums(lua)?;
    enums::seal_generated_enums(lua)?;
    enums::publish_enums_for_screen(lua.state_mut(), bootstrap_screen);
    api_surface_wrapper::wrap_undeclared_c_functions(lua)?;
    crate::c_api::absent_namespaces::remove(lua.state_mut())?;
    copy_legacy_unit_globals_to_secureenv(lua)?;
    let screen_kind = state.borrow().screen_kind;
    install_secure_runtime_surface(lua, screen_kind)?;
    api_surface_wrapper::wrap_undeclared_c_functions(lua)?;
    hide_host_tables(lua)?;
    finalize_lua_bootstrap(lua, &state)?;
    Ok(())
}

/// The client has no `debug` table and no name for the secure environment (clean-room 374).
/// Both stay in the registry, from which the chunks of the host get them.
fn hide_host_tables(lua: &mut rilua::Lua) -> crate::Result<()> {
    let debug = LuaApiMut::get_global_val(lua, "debug");
    registry_set(lua.state_mut(), DEBUG_TABLE_KEY, debug);
    LuaApiMut::set_global_val(lua, "debug", Val::Nil)?;
    LuaApiMut::set_global_val(lua, "__secureenv", Val::Nil)?;
    Ok(())
}

fn initialize_bootstrap_registry_and_secure_base(
    lua: &mut rilua::Lua,
    state: &Rc<RefCell<SimState>>,
) -> crate::Result<()> {
    registry::init_registry_tables(lua, state)?;
    #[cfg(modern_retail_api)]
    {
        super::globals::real::table_extensions::register_wipe(lua.state_mut())?;
        super::globals::real::string_extensions::register_trim(lua.state_mut())?;
    }
    bootstrap::init_shared_bootstrap(lua)?;
    if cfg!(modern_retail_api) {
        // R88ag/R88af.3 formatter; other profiles keep master's patch (timer_layout). Evidence: pr46-49-decomp-answers.md, sections R88ag, R88af.3.
        crate::lua_api::string_format::patch_string_format(lua)?;
    }
    // The only producer of `settablesecurity`, `secretwrap`, `secretunwrap` and `issecretvalue`
    // on these clients. Before the helpers, which fill only missing names, and before the secure
    // publication, so that both environments share one function value.
    #[cfg(modern_retail_api)]
    rilua::table_security::register_table_security(lua)?;
    super::globals::security::register_environment_helpers(lua)?;
    super::globals::missing_surface::register_secure_environment_base_globals(lua)?;
    LuaApiMut::register_function(lua, "forceinsecure", forceinsecure)?;
    if crate::client_profile::is_active_retail_12_1_5() {
        super::globals::utility_system_spell::register_secure_environment_base_globals(lua)?;
        // The secure environment snapshots `_G`, so install the native table first.
        super::globals::real::bit_library::register_all(lua)?;
    }
    super::globals::utility_system_spell::register_string_aliases(lua.state_mut())?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::globals::real::math_extensions::register_fast_random_alias(lua)?;
    }
    Ok(())
}

fn initialize_secure_environment_core(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Legacy profiles still need this table for their post-bootstrap snapshot.
    // C API namespace peers are created only by the Retail 12.1.5-gated helpers.
    super::globals::security::create_secure_environment(lua)?;
    // R88n.10/R88n.11 part 1 verify Constants and Enum are installed after creation. Evidence: pr46-49-decomp-answers.md, sections R88n.10, R88n.11.
    crate::c_api::c_ui_color::register(lua)?;
    super::globals::real::mixins::register(lua)?;
    publish_unknown_bootstrap_globals(lua)?;
    enums::init_enum_globals(lua)?;
    frames::init_frame_metatable(lua)
}

fn register_runtime_surface_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    trace_debug_getter_values(lua, "before_runtime_bootstrap");
    bootstrap::init_runtime_surface_bootstrap(lua)?;
    super::globals::real::display_scale::register(lua)?;
    super::globals::real::screenshot::register(lua)?;
    super::env_runtime::register_screen_dimensions(lua.state_mut());
    #[cfg(modern_retail_api)]
    super::globals::real::profession_spell_selection::register(lua)?;
    trace_debug_getter_values(lua, "after_runtime_bootstrap");
    Ok(())
}

fn register_permanent_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    trace_debug_getter_values(lua, "before_permanent_bootstrap");
    crate::lua_api::workarounds::apply_permanent_bootstrap(lua)?;
    trace_debug_getter_values(lua, "after_permanent_bootstrap");
    // Forever 70707 PerformanceDocumentation.lua:39,66,76.
    super::globals::real::performance_inputs::register(lua)?;
    Ok(())
}

fn register_temporary_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    trace_debug_getter_values(lua, "before_temporary_bootstrap");
    crate::c_api::luaobject::register_runtime(lua)?;
    crate::c_api::c_combat_log::filter_records::register_filters(lua)?;
    crate::c_api::c_function_containers::register(lua.state_mut())?;
    crate::lua_api::workarounds::apply_temporary_bootstrap(lua)?;
    trace_debug_getter_values(lua, "after_temporary_bootstrap");
    Ok(())
}

fn register_runtime_api_functions(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::kiosk::register(lua.state_mut())?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_runtime_client_services(lua)?;
    super::globals::real::performance_observations::register(lua.state_mut())?;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath",
        classic_client_api
    ))]
    super::globals::real::battle_net_friends::register(lua)?;
    register_runtime_game_services(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::performance_bar::register(lua.state_mut())?;
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    super::globals::real::battle_net_account::register(lua)?;
    crate::c_api::c_tts_settings::register(lua)?;
    crate::c_api::c_click_bindings::register(lua)?;
    #[cfg(modern_retail_api)]
    crate::c_api::c_click_bindings_spell::register(lua.state_mut())?;
    crate::c_api::c_curve_util::register(lua)?;
    crate::c_api::seconds_formatter::register(lua)?;
    crate::c_api::duration_text_binding::register(lua)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_runtime_client_services(lua: &mut rilua::Lua) -> crate::Result<()> {
    crate::c_api::c_frame_manager::register(lua.state_mut())?;
    #[cfg(feature = "retail-12-1-5")]
    crate::c_api::c_sound::vocal_errors::register(lua.state_mut())?;
    super::globals::real::game_message_info::register(lua)?;
    crate::c_api::event_toasts::register(lua.state_mut())?;
    super::globals::real::dangerous_scripts::register(lua)?;
    super::globals::real::battle_net_account::register(lua)?;
    super::globals::real::bnet_friend_actions::register(lua)?;
    Ok(())
}

fn register_runtime_game_services(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::globals::real::performance_metrics::register(lua.state_mut())?;
    super::globals::real::sound_drivers::register_all(lua)?;
    super::globals::real::console_presentation::register(lua)?;
    super::globals::real::heal_prediction::register(lua)?;
    super::globals::real::taxi_map::register(lua)?;
    super::globals::real::tabard_vendor::register(lua)?;
    super::globals::real::region::register(lua)?;
    super::globals::real::web_ticket::register(lua)?;
    super::globals::real::character_list_flags::register(lua)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::globals::real::secure_references::register(lua)?;
    }
    super::globals::real::debug_environment::register_run_script(lua)?;
    super::globals::real::debug_stack::register(lua)?;
    super::globals::real::release_timer::register(lua)?;
    super::globals::real::lfg_role_check::register(lua)?;
    super::globals::real::lfd_role_restrictions::register(lua)?;
    super::globals::real::secure_helpers::register(lua)?;
    super::globals::real::totems::register(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    super::globals::real::runes::register(lua)?;
    super::globals::real::bank_reagents::register(lua)?;
    crate::c_api::action_combat_range_check::register(lua.state_mut())?;
    Ok(())
}

fn register_profile_bootstrap_with_progress_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    trace_debug_getter_values(lua, "before_profile_bootstrap");
    register_profile_bootstrap(lua)?;
    trace_debug_getter_values(lua, "after_profile_bootstrap");
    // Publish the modeled requirement queries after profile bootstrap.
    super::globals::real::quest_dialog::register_progress_requirement_globals(lua)?;
    Ok(())
}

fn register_profile_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-wrath")]
    crate::wrath::init(lua)?;
    #[cfg(feature = "client-mists")]
    {
        crate::mists::init(lua)?;
        crate::c_api::mists_reputation_list::register(lua.state_mut())?;
        crate::c_api::item_spell::register_mists_legacy_globals(lua.state_mut())?;
    }
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    crate::era::init(lua)?;
    #[cfg(feature = "retail-12-1-0")]
    crate::ptr::init(lua)?;
    if crate::lua_api::addon_modules::enabled() {
        crate::lua_api::addon_modules::initialize(lua.state_mut())?;
    }
    Ok(())
}

fn install_secure_runtime_surface(
    lua: &mut rilua::Lua,
    screen_kind: ScreenKind,
) -> crate::Result<()> {
    super::globals::real::protected_globals::install(lua)?;
    remove_host_libraries(lua)?;
    // Before the snapshot, so that the secure `Blizzard_Colors` of Forever has the model.
    crate::c_api::c_color_overrides::register(lua)?;
    // temporary: `_G` snapshot where native publication is UNKNOWN, after protected-global wrapping.
    copy_globals_into_secureenv_without_publication_evidence(lua)?;
    super::globals::security::log_secure_nil_reads(lua)?;
    if crate::lua_api::addon_modules::enabled() {
        crate::lua_api::addon_modules::install_secure_import(lua.state_mut())?;
    }
    // retire-workarounds-96: Forever flag-3 counterparts for the six retired
    // Unit globals; must run after the snapshot above. Other profiles no-op.
    publish_forever_verified_unit_globals(lua)?;
    #[cfg(feature = "forbidden-aspects")]
    super::script_object_transfer::install(lua)?;
    enable_taint_and_wrap_loadstring(lua)?;
    // temporary: lt-635e. Keep the full snapshot private to secure-mode and replay chunks.
    super::globals::security::create_secure_replay_environment(lua)?;
    remove_wrath_sandbox_globals(lua)?;
    publish_verified_members(lua, screen_kind)
}

fn publish_verified_members(lua: &mut rilua::Lua, screen_kind: ScreenKind) -> crate::Result<()> {
    let unmodeled =
        crate::c_api::publish_verified_secure_namespace_members(lua.state_mut(), screen_kind)?;
    if unmodeled > 0 {
        tracing::debug!(
            unmodeled_members = unmodeled,
            "R88y verified members have no simulator implementation"
        );
    }
    // VERIFIED for Retail, PTR, Forever and Mists: only a secure environment can have this name.
    // The captures of the other clients do not have it.
    LuaApiMut::set_global_val(lua, "GetForbiddenObjectTable", Val::Nil)?;
    frames::init_frame_metatable(lua)
}

#[cfg(test)]
mod tests {
    use super::{global_slots_disabled_from_env, install_global_slots_from_env};
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::env::WowLuaAppData;
    use crate::lua_api::state::SimState;
    use rilua::{Lua, LuaApi, LuaApiMut};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn global_slots_disable_flag_parses_exact_one() {
        assert!(global_slots_disabled_from_env(Some("1")));
        assert!(!global_slots_disabled_from_env(Some("0")));
        assert!(!global_slots_disabled_from_env(Some("")));
        assert!(!global_slots_disabled_from_env(None));
    }

    #[test]
    fn install_global_slots_from_env_skips_when_disabled() {
        let mut lua = Lua::new().expect("fresh rilua VM");
        lua.state_mut()
            .set_app_data(WowLuaAppData::new(Rc::new(RefCell::new(
                SimState::default(),
            ))));

        install_global_slots_from_env(&mut lua, Some("1"));

        let app = lua
            .state()
            .app_data::<WowLuaAppData>()
            .expect("app data should exist");
        assert!(app.global_slots.is_none());
    }

    #[test]
    fn loadstring_skips_a_leading_utf8_bom() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                local f, err = loadstring("\239\187\191return 1")
                local inner, inner_err = loadstring("return 1 \239\187\191")
                return tostring(f and f()) .. "|" .. tostring(err) .. "|" .. tostring(inner)
                "#,
            )
            .expect("loadstring probe should run");
        assert_eq!(result, "1|nil|nil");
    }
}
