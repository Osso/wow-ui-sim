//! Post-load workarounds that are still required on the live rilua path.

mod logging;
pub(crate) mod permanent;
mod runtime_surfaces;
mod temporary;
pub(crate) use temporary::lfg_encounters::get_search_result_encounter_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use temporary::pvp_talent_defaults::pvp_slot_default;
pub(crate) use temporary::secure_env_global_snapshot::{
    copy_globals_into_secureenv_without_publication_evidence,
    refresh_missing_globals_for_secure_addon,
};
pub(crate) use temporary::secure_legacy_unit_globals::{
    copy_legacy_unit_globals_to_secureenv, publish_forever_verified_unit_globals,
};

pub(crate) use temporary::wrath_minimap_ping_coordinates;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::{wrath_arena_roster, wrath_attack_action};

#[cfg(not(modern_retail_api))]
pub(crate) use temporary::unit_modifier_defaults::register_all as register_unit_modifier_defaults;
#[cfg(feature = "client-wrath")]
pub(crate) use temporary::wrath_startup_defaults;

pub(crate) use temporary::pet_spec_catalog_default::default_catalog as default_pet_spec_catalog;

use logging::log_step;
#[cfg(not(modern_retail_api))]
pub(crate) use runtime_surfaces::patch_account_store_set_storefront;
pub(crate) use runtime_surfaces::patch_shared_xml_anim_mixins;
use runtime_surfaces::*;

struct WorkaroundStep {
    label: &'static str,
    apply: fn(&crate::lua_api::WowLuaEnv),
}

const POST_LOAD_WORKAROUNDS: &[WorkaroundStep] = &[
    #[cfg(all(not(feature = "retail-12-1-5"), not(feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_ui_parent_panel_toggles",
        apply: patch_ui_parent_panel_toggles,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_character_select_selected_name",
        apply: patch_character_select_selected_name,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_character_frame_title_refresh",
        apply: patch_character_frame_title_refresh,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_fog_of_war_pin_mixin",
        apply: patch_fog_of_war_pin_mixin,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_map_exploration_pin_mixin",
        apply: patch_map_exploration_pin_mixin,
    },
    #[cfg(all(not(feature = "retail-12-1-5"), not(feature = "client-wowforever")))]
    WorkaroundStep {
        label: "patch_paging_controls_page_text",
        apply: patch_paging_controls_page_text,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_talent_edge_frame_level_sync",
        apply: patch_talent_edge_frame_level_sync,
    },
    #[cfg(not(modern_retail_api))]
    WorkaroundStep {
        label: "patch_legacy_store_escape",
        apply: patch_legacy_store_escape,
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

pub(crate) fn apply_temporary_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_temporary_state_bootstrap(lua)?;
    apply_temporary_namespace_bootstrap(lua)
}

fn apply_temporary_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    use rilua::LuaApiMut;

    temporary::build_identity_defaults::apply_bootstrap(lua)?;
    temporary::garrison_mission_lists::apply_bootstrap(lua)?;
    apply_runtime_state_bootstrap(lua)?;
    apply_secure_and_store_state_bootstrap(lua)?;
    // Replace the legacy shim's mission-list functions, not its combat-ally stub.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::c_garrison_mission_lists::register(lua.state_mut())?;
    Ok(())
}

fn apply_runtime_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    crate::c_api::c_event_scheduler::apply_bootstrap(lua)?;
    temporary::ptr_bank_default::apply_bootstrap(lua)?;
    crate::c_api::private_aura_callbacks::apply_bootstrap(lua)?;
    #[cfg(not(modern_retail_api))]
    temporary::zone_story_default::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_secure_and_store_state_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::secure_reference_defaults::apply_bootstrap(lua)?;
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    temporary::legacy_store_ui::apply_availability_bootstrap(lua)?;
    Ok(())
}

fn apply_temporary_namespace_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_core_temporary_namespace_bootstrap(lua)?;
    #[cfg(not(modern_retail_api))]
    apply_feature_temporary_namespace_bootstrap(lua)?;
    Ok(())
}

fn apply_core_temporary_namespace_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_core_foundation_defaults(lua)?;
    #[cfg(not(modern_retail_api))]
    temporary::kiosk_namespace_defaults::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_foundation_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    apply_core_foundation_frame_defaults(lua)?;
    apply_core_dispatcher_and_format_defaults(lua)
}

fn apply_core_foundation_frame_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(modern_retail_api))]
    temporary::addons_beta_policy_defaults::apply_bootstrap(lua)?;
    temporary::character_services_defaults::apply_bootstrap(lua)?;
    #[cfg(not(modern_retail_api))]
    apply_core_foundation_journal_defaults(lua)?;
    #[cfg(not(modern_retail_api))]
    temporary::camera_tutorial_defaults::apply_bootstrap(lua)?;
    apply_core_foundation_environment_defaults(lua)
}

fn apply_core_foundation_environment_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::debug_environment_defaults::apply_bootstrap(lua)?;
    temporary::shared_character_services_defaults::apply_bootstrap(lua)?;
    Ok(())
}

#[cfg(not(modern_retail_api))]
fn apply_core_foundation_journal_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::achievement_search_preview::apply_bootstrap(lua)?;
    Ok(())
}

fn apply_core_dispatcher_and_format_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(modern_retail_api))]
    apply_dispatcher_defaults(lua)?;
    temporary::glue_character_select_defaults::apply_bootstrap(lua)?;
    Ok(())
}

#[cfg(not(modern_retail_api))]
fn apply_dispatcher_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::dispatcher_callback_defaults::apply_bootstrap(lua)?;
    temporary::dispatcher_surface::apply_bootstrap(lua)
}

#[cfg(not(modern_retail_api))]
fn apply_feature_temporary_namespace_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    temporary::scripted_animation_effect_defaults::apply_bootstrap(lua)?;
    temporary::transmog_sets_defaults::apply_bootstrap(lua)?;
    Ok(())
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

#[cfg(not(modern_retail_api))]
pub(crate) fn patch_dispatcher_surface_for_addon_load(env: &crate::lua_api::LoaderEnv<'_>) {
    let _ = temporary::dispatcher_surface::patch_for_addon_load(env);
}

#[cfg(not(modern_retail_api))]
pub(crate) fn patch_achievement_search_preview_for_addon_load(env: &crate::lua_api::LoaderEnv<'_>) {
    let _ = temporary::achievement_search_preview::patch_for_addon_load(env);
}

fn runtime_surface_patch_functions(folder_name: &str) -> Option<&'static [&'static str]> {
    Some(match folder_name {
        "Blizzard_CharacterSelectNavBar" => &["__wow_patch_character_select_nav_bar"],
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

#[cfg(feature = "client-mists")]
fn apply_mists_post_load(env: &crate::lua_api::WowLuaEnv) {
    crate::mists::post_load::apply(env);
}

pub fn apply_post_event(env: &crate::lua_api::WowLuaEnv) {
    show_chat_after_startup(env);
    #[cfg(not(modern_retail_api))]
    refresh_character_frame_surface(env);
}

fn show_chat_after_startup(env: &crate::lua_api::WowLuaEnv) {
    let screen = env.state().borrow().screen_kind;
    // Retail/PTR/Forever Login's GlueParent owns chat visibility. Preserve the
    // legacy profiles' existing post-event chat fixture outside that scope.
    let is_modeled_login = screen == crate::screen::ScreenKind::Login
        && crate::c_api::game_mode_display::modern_profile();
    if screen != crate::screen::ScreenKind::CharacterSelect && !is_modeled_login {
        crate::lua_api::chat_init::show_chat_frame(env);
    }
}

pub fn apply_for_runtime_addon_load(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    #[cfg(feature = "client-mists")]
    crate::mists::post_load::apply_for_runtime_addon_load(env, addon_name);
    patch_runtime_core_addon_surfaces(env, addon_name);
    #[cfg(not(modern_retail_api))]
    if addon_name == "Blizzard_Collections" {
        patch_toggle_collections_journal_for_runtime_addon_load(env);
    }
    patch_runtime_feature_addon_surfaces(env, addon_name);
}

fn patch_runtime_core_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    #[cfg(all(not(feature = "retail-12-1-5"), not(feature = "client-wowforever")))]
    if addon_name == "Blizzard_PagedContent" {
        temporary::paging_controls_page_text::patch_loader(env);
    }
    #[cfg(not(modern_retail_api))]
    if matches!(
        addon_name,
        "Blizzard_SharedTalentUI" | "Blizzard_PlayerSpells"
    ) {
        temporary::talent_edge_frame_level_sync::patch_loader(env);
    }
    patch_runtime_map_addon_surfaces(env, addon_name);
}

fn patch_runtime_feature_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    #[cfg(not(modern_retail_api))]
    if matches!(addon_name, "Blizzard_ArtifactUI" | "Blizzard_Colors") {
        patch_item_quality_color_data_methods(env);
    }
    // Retail's Lua source and Rust surface already own the storefront setter.
    #[cfg(not(modern_retail_api))]
    if addon_name == "Blizzard_AccountStore" {
        let _ = patch_account_store_set_storefront(env);
    }
    if addon_name == "Blizzard_DamageMeter" {
        patch_damage_meter_initial_scrollbox_extent(env);
    }
}

fn patch_runtime_map_addon_surfaces(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if addon_name == "Blizzard_MapCanvas" && !crate::client_profile::ACTIVE.shares_retail_12_api() {
        let _ = temporary::map_canvas_scroll_container_legacy::patch(env);
    }
    if matches!(
        addon_name,
        "Blizzard_MapCanvas"
            | "Blizzard_SharedMapDataProviders"
            | "Blizzard_WorldMap"
            | "Blizzard_BattlefieldMap"
    ) {
        #[cfg(not(modern_retail_api))]
        patch_fog_of_war_pin_mixin_for_runtime_addon_load(env);
        #[cfg(not(modern_retail_api))]
        patch_map_exploration_pin_mixin_for_runtime_addon_load(env);
    }
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn runtime_surface_exposes_post_load_patch_globals() {
        // patch_runtime_surface_for_addon_load calls these by global name from
        // other chunks; if the bootstrap keeps them local, it silently no-ops.
        let env = WowLuaEnv::new().expect("env should initialize");
        for patch_fn in [
            "__wow_patch_character_select_nav_bar",
            "__wow_patch_fog_of_war_pin_methods",
        ] {
            let is_function: bool = env
                .eval(&format!(r#"return type({patch_fn}) == "function""#))
                .expect("patch global probe should run");
            assert!(is_function, "{patch_fn} should be a global function");
        }
    }
}
