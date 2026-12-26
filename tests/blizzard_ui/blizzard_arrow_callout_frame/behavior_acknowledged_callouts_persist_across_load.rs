//! Behavior probe for ArrowCalloutFrame acknowledged-callout cvar persistence.
#![cfg(modern_retail_api)]

use crate::common::blizzard_addon_harness::new_blizzard_addon_env;
use crate::common::panel_fixtures::{
    blizzard_ui_dir, clear_recorded_lua_errors, load_panel_addons, recorded_lua_errors,
};
use wow_ui_sim::loader::load_addon;

const ROOT: &str = "Blizzard_ArrowCalloutFrame";
const ACKNOWLEDGE_CALLOUTS_PROBE: &str = r#"
C_ArrowCalloutManager.AcknowledgeCallout(7)
C_ArrowCalloutManager.AcknowledgeCallout(13)
C_ArrowCalloutManager.AcknowledgeCallout(99)

return GetCVar("acknowledgedArrowCallouts")
"#;
const ACKNOWLEDGE_ANOTHER_CALLOUT_PROBE: &str = r#"
C_ArrowCalloutManager.AcknowledgeCallout(8)

return GetCVar("acknowledgedArrowCallouts")
"#;

#[test]
fn acknowledged_callouts_persist_through_cvar_across_fresh_load() {
    let persisted_cvar: String = load_arrow_callout_env(None)
        .eval(ACKNOWLEDGE_CALLOUTS_PROBE)
        .expect("acknowledging callouts should run cleanly");
    assert_eq!(
        persisted_cvar, "7,13,99",
        "acknowledgedArrowCallouts should serialize the acknowledged set in sorted order"
    );

    let rewritten_cvar: String = load_arrow_callout_env(Some(&persisted_cvar))
        .eval(ACKNOWLEDGE_ANOTHER_CALLOUT_PROBE)
        .expect("reloaded acknowledged callout probe should run cleanly");
    assert_eq!(
        rewritten_cvar, "7,8,13,99",
        "a fresh load should keep the callouts that the CVar has"
    );
}

fn load_arrow_callout_env(acknowledged_cvar: Option<&str>) -> wow_ui_sim::lua_api::WowLuaEnv {
    let ui_dir = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui_dir);

    if let Some(value) = acknowledged_cvar {
        env.state()
            .borrow_mut()
            .cvars
            .set("acknowledgedArrowCallouts", value);
    }

    load_panel_addons(&env);
    clear_recorded_lua_errors(&env);
    load_addon(&env.loader_env(), &arrow_callout_toc())
        .expect("Blizzard_ArrowCalloutFrame should load directly from its TOC");

    let errors = recorded_lua_errors(&env);
    assert!(
        errors.is_empty(),
        "{ROOT} should load without recorded Lua errors:\n  {}",
        errors.join("\n  ")
    );

    env
}

fn arrow_callout_toc() -> std::path::PathBuf {
    blizzard_ui_dir()
        .join(ROOT)
        .join("Blizzard_ArrowCalloutFrame.toc")
}
