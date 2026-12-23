//! Original Wrath `Blizzard_ItemSocketingUI` loads and opens.
#![cfg(feature = "client-wrath")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// `Blizzard_ItemSocketingUI.xml:271-275` removes the tooltip backdrop in `OnLoad`.
#[test]
fn wrath_item_socketing_loads_opens_and_closes() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            ItemSocketingFrame_LoadUI()
            assert(ItemSocketingFrame, "socketing frame missing")
            ShowUIPanel(ItemSocketingFrame)
            assert(ItemSocketingFrame:IsShown())
            ItemSocketingCloseButton:Click()
            assert(not ItemSocketingFrame:IsShown())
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
    lua_error_output::assert_no_lua_errors("wrath item socketing", &stdout, &stderr);
}
