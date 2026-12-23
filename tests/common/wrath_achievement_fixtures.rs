//! Native consumers of the old achievement UI. Wrath and Mists ship it: the Mists
//! TOC selects Cata/Blizzard_AchievementUI.lua and Classic/..._Shared.lua, not the
//! Mainline files. Cached FrameXML expectations are INFERRED: these tests are
//! simulator evidence, not authenticated client execution.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Vendor values that differ between the two copies of the old UI.
/// Wrath: Blizzard_AchievementUI.lua and .xml. Mists: Cata/Blizzard_AchievementUI.lua
/// lines 28-49 (tabs), 529 (event), 808-832 (style), and .xml line 3310 (dropdown).
const WRATH_VALUES: &str = r#"
    local STATS_TAB = 2
    local FILTER_DROPDOWN = "AchievementFrameFilterDropDown"
    local FILTER_WIDTH, FILTER_HEIGHT = 110, 32
    local TRACKED_EVENT = "TRACKED_ACHIEVEMENT_UPDATE"
    local function isSaturated(row) return row.saturated == true end
"#;
const MISTS_VALUES: &str = r#"
    local STATS_TAB = 3
    local FILTER_DROPDOWN = "AchievementFrameFilterDropdown"
    local FILTER_WIDTH, FILTER_HEIGHT = 118, 22
    local TRACKED_EVENT = "TRACKED_ACHIEVEMENT_LIST_CHANGED"
    local function isSaturated(row) return row.saturatedStyle == "normal" end
"#;

pub fn assert_native(script: &str) -> bool {
    let values = if ACTIVE == ClientProfile::Mists {
        MISTS_VALUES
    } else {
        WRATH_VALUES
    };
    with_native(|env| {
        env.exec(&format!("{values}{script}"))
            .expect("native achievement consumer should satisfy its contract");
    })
}

pub fn with_native(assertions: impl FnOnce(&WowLuaEnv)) -> bool {
    let env = match ACTIVE {
        ClientProfile::Wrath => load_wrath(),
        ClientProfile::Mists => load_mists(),
        _ => return false,
    };
    assert_lane_errors_empty(&env);
    assertions(&env);
    assert_lane_errors_empty(&env);
    true
}

fn load_wrath() -> WowLuaEnv {
    let env = load_core();
    let loaded = super::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &super::blizzard_ui_dir(),
        &["Blizzard_AchievementUI"],
        &[],
    );
    assert_eq!(loaded, ["Blizzard_AchievementUI"]);
    super::fire_addon_loaded(&env, "Blizzard_AchievementUI");
    env
}

/// The production start. LoadAddOn sends ADDON_LOADED, on which the vendor creates
/// the category buttons (Classic/Blizzard_AchievementUI_Shared.lua:149).
fn load_mists() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Mists achievement environment");
    super::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(r#"assert(C_AddOns.LoadAddOn("Blizzard_AchievementUI"))"#)
        .expect("load the Mists achievement UI");
    env
}

pub fn assert_lazy(script: &str) -> bool {
    if ACTIVE != ClientProfile::Wrath {
        return false;
    }
    let env = load_core();
    env.exec(script)
        .expect("native Wrath achievement lazy-load consumer should succeed");
    assert_lane_errors_empty(&env);
    true
}

fn assert_lane_errors_empty(env: &WowLuaEnv) {
    let errors: Vec<_> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| message.contains("Achievement") || message.contains("Achivement"))
        .cloned()
        .collect();
    assert!(errors.is_empty(), "native AchievementUI errors: {errors:?}");
}

const _: [fn(&str) -> bool; 2] = [assert_native, assert_lazy];

fn load_core() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Wrath achievement environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![super::blizzard_ui_dir()];
    let toc = wow_ui_sim::client_profile::blizzard_ui_framexml_toc()
        .expect("native Wrath FrameXML TOC should exist");
    load_addon(&env.loader_env(), &toc).expect("native Wrath FrameXML should load in TOC order");
    env
}
