//! Original Mists `Blizzard_CombatLog` over an empty history.
#![cfg(feature = "client-mists")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// `Classic/Blizzard_CombatLog.lua:582-603` seeks the newest entry and refilters;
/// each quick button repeats it.
#[test]
fn mists_combat_log_refilters_an_empty_history() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            assert(C_AddOns.LoadAddOn("Blizzard_CombatLog"))
            assert(C_CombatLog.SeekToNewestEntry() == false)
            Blizzard_CombatLog_Refilter()
            assert(CombatLogUpdateFrame.refiltering == false, "refilter did not finish")
            CombatLogQuickButtonFrameButton1:Click()
            CombatLogQuickButtonFrameButton2:Click()
            "#,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors("mists combat log", &stdout, &stderr);
}
