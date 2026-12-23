//! The Classic combat log window is docked, so its tab shows it.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

#[test]
fn classic_combat_log_tab_shows_the_docked_window() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            assert(select(9, GetChatWindowInfo(2)) == 2, "combat log dock position")
            assert(ChatFrame2.isDocked and ChatFrame2Tab:IsShown())
            assert(not ChatFrame2:IsShown())
            ChatFrame2Tab:Click("LeftButton")
            assert(ChatFrame2:IsShown() and not ChatFrame1:IsShown())
            ChatFrame1Tab:Click("LeftButton")
            assert(ChatFrame1:IsShown() and not ChatFrame2:IsShown())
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
    lua_error_output::assert_no_lua_errors("classic chat dock", &stdout, &stderr);
}
