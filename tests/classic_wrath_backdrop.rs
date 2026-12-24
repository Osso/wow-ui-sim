//! Wrath applies XML `<Backdrop>` elements to the frame backdrop.
#![cfg(feature = "client-wrath")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

const CHECKS: &str = r#"
    local tooltip = CreateFrame("GameTooltip", "BackdropProbe", nil, "GameTooltipTemplate")
    local info = assert(tooltip:GetBackdrop(), "template backdrop missing")
    assert(info.bgFile == "Interface\\Tooltips\\UI-Tooltip-Background", info.bgFile)
    assert(info.edgeFile == "Interface\\Tooltips\\UI-Tooltip-Border", info.edgeFile)
    assert(info.tile and info.tileSize == 16 and info.edgeSize == 16)
    assert(info.insets.left == 5 and info.insets.bottom == 5)

    assert(GameMenuFrame:GetBackdrop().edgeFile:find("UI-DialogBox-Border", 1, true))

    local frame = CreateFrame("Frame")
    assert(frame:GetBackdrop() == nil)
    frame:SetBackdrop({ bgFile = "bg", edgeSize = 8, insets = { top = 3 } })
    assert(frame:GetBackdrop().insets.top == 3)
    frame:SetBackdropColor(0, 0.5, 0, 1)
    assert(select(2, frame:GetBackdropColor()) == 0.5)
    assert(frame:GetBackdropBorderColor() == 1)
    frame:SetBackdrop(nil)
    assert(frame:GetBackdrop() == nil)
"#;

#[test]
fn wrath_backdrops_come_from_xml_and_scripts() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            CHECKS,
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
    lua_error_output::assert_no_lua_errors("wrath backdrop", &stdout, &stderr);
}
