use std::path::Path;

use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_addon,
    load_startup_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

/// Full Game-screen UI load without touching the process-wide bytecode cache
/// mode, so several tests in one test process can each build their own UI.
pub(crate) fn load_full_game_ui() -> Result<WowLuaEnv, String> {
    let env = WowLuaEnv::new().map_err(|error| format!("create full-UI environment: {error}"))?;
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);

    let blizzard_ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .map_err(|error| format!("resolve synced Blizzard UI addon path: {error}"))?;
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui.clone()];
    crate::common::load_edit_mode_startup_fixture(&env);
    env.gc_stop();

    // Same discovery as the wow-sim Game startup, including LoD bootstrap-only nodes.
    for addon in discover_blizzard_startup_addons_for_screen(&blizzard_ui, ScreenKind::Game) {
        match addon.kind {
            StartupAddonLoadKind::Full => load_blizzard_addon(&env, &addon.name, &addon.toc_path)?,
            StartupAddonLoadKind::BootstrapOnly => {
                load_blizzard_bootstrap(&env, &addon.name, &addon.toc_path)?
            }
        }
    }

    env.sync_string_metatable_to_global_string();
    apply_post_load_workarounds(&env)?;
    env.gc_restart_after_bootstrap()
        .map_err(|error| format!("restart bootstrap GC: {error}"))?;
    fire_startup_events(&env)?;
    Ok(env)
}

pub(crate) fn load_blizzard_addon(
    env: &WowLuaEnv,
    name: &str,
    toc_path: &Path,
) -> Result<(), String> {
    let error_count = lua_error_count(env);
    load_addon(&env.loader_env(), toc_path).map_err(|error| {
        format!(
            "load Blizzard addon `{name}` from {}: {error}",
            toc_path.display()
        )
    })?;
    ensure_no_new_lua_errors(
        env,
        error_count,
        &format!("loading Blizzard addon `{name}`"),
    )?;

    let error_count = lua_error_count(env);
    env.fire_event_with_args("ADDON_LOADED", &[env.lua_string(name)])
        .map_err(|error| format!("fire ADDON_LOADED for `{name}`: {error}"))?;
    ensure_no_new_lua_errors(
        env,
        error_count,
        &format!("firing ADDON_LOADED for `{name}`"),
    )?;

    if name == "Blizzard_EnvironmentCleanup" {
        env.loader_env()
            .restore_post_cleanup_globals()
            .map_err(|error| {
                format!("restore post-cleanup globals after Blizzard addon `{name}`: {error}")
            })?;
    }
    Ok(())
}

fn load_blizzard_bootstrap(env: &WowLuaEnv, name: &str, toc_path: &Path) -> Result<(), String> {
    let error_count = lua_error_count(env);
    load_startup_addon(
        &env.loader_env(),
        toc_path,
        StartupAddonLoadKind::BootstrapOnly,
        None,
    )
    .map_err(|error| {
        format!(
            "load bootstrap of Blizzard addon `{name}` from {}: {error}",
            toc_path.display()
        )
    })?;
    ensure_no_new_lua_errors(
        env,
        error_count,
        &format!("loading bootstrap of Blizzard addon `{name}`"),
    )
}

fn apply_post_load_workarounds(env: &WowLuaEnv) -> Result<(), String> {
    let error_count = lua_error_count(env);
    env.apply_post_load_workarounds();
    ensure_no_new_lua_errors(env, error_count, "applying post-load workarounds")
}

fn fire_startup_events(env: &WowLuaEnv) -> Result<(), String> {
    let error_count = lua_error_count(env);
    fire_startup_events_for_screen(env, ScreenKind::Game);
    ensure_no_new_lua_errors(env, error_count, "firing game startup events")
}

fn lua_error_count(env: &WowLuaEnv) -> usize {
    env.state().borrow().lua_errors.len()
}

fn ensure_no_new_lua_errors(
    env: &WowLuaEnv,
    previous_count: usize,
    operation: &str,
) -> Result<(), String> {
    let state = env.state().borrow();
    let approved = approved_baseline_headlines();
    let new_errors: Vec<&String> = state.lua_errors[previous_count..]
        .iter()
        .filter(|error| !approved.contains(&error_headline(error)))
        .collect();
    if new_errors.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{operation} produced {} Lua error(s):\n{}",
        new_errors.len(),
        new_errors
            .iter()
            .map(|error| error.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    ))
}

#[cfg(feature = "client-retail")]
const APPROVED_BASELINE: Option<&str> =
    Some(include_str!("../../docs/baselines/retail-lua-errors.json"));
#[cfg(feature = "client-wowforever")]
const APPROVED_BASELINE: Option<&str> = Some(include_str!(
    "../../docs/baselines/wowforever-lua-errors.json"
));
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const APPROVED_BASELINE: Option<&str> = None;

/// Approved Blizzard-side startup errors recorded in the profile's
/// `docs/baselines/<profile>-lua-errors.json`; the preload accepts exactly
/// those and still rejects every other startup error.
fn approved_baseline_headlines() -> Vec<String> {
    let Some(json) = APPROVED_BASELINE else {
        return Vec::new();
    };
    let records: Vec<serde_json::Value> =
        serde_json::from_str(json).expect("approved lua-errors baseline must be valid JSON");
    records
        .iter()
        .filter_map(|record| record["message"].as_str())
        .map(error_headline)
        .collect()
}

/// First line of an error, with the generated template-handler digest removed
/// because it changes whenever unrelated generated handlers change.
fn error_headline(message: &str) -> String {
    const DIGEST_PREFIX: &str = "template-method-handler-no-global-slots/";
    let line = message.lines().next().unwrap_or_default();
    let line = line.strip_prefix("Lua Error: ").unwrap_or(line);
    match line.find(DIGEST_PREFIX) {
        Some(start) => {
            let digest_start = start + DIGEST_PREFIX.len();
            let digest_end = line[digest_start..]
                .find(':')
                .map_or(line.len(), |offset| digest_start + offset);
            format!("{}{}", &line[..digest_start], &line[digest_end..])
        }
        None => line.to_owned(),
    }
}
