//! Original Wrath `Blizzard_CombatText` shows the entering-combat message.
#![cfg(feature = "client-wrath")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

/// `Blizzard_CombatText.lua:537` selects the tracked unit before it registers events;
/// `:607` scrolls the line with the degree `cos`.
#[test]
fn wrath_combat_text_loads_and_shows_entering_combat() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            assert(math.abs(cos(90)) < 1e-9 and sin(90) == 1, "degree aliases")
            assert(LoadAddOn("Blizzard_CombatText"))
            COMBAT_TEXT_SHOW_COMBAT_STATE = "1"
            CombatText_UpdateDisplayedMessages()
            CombatText_OnEvent(CombatText, "PLAYER_REGEN_DISABLED")
            local shown
            for index = 1, NUM_COMBAT_TEXT_LINES do
                local line = _G["CombatText" .. index]
                shown = shown or (line:IsShown() and line:GetText() == ENTERING_COMBAT)
            end
            assert(shown, "no entering-combat line")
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
    lua_error_output::assert_no_lua_errors("wrath combat text", &stdout, &stderr);
}
