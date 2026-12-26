#![cfg(feature = "client-wowforever")]

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

const VISIBLE_STATS: &str = r#"
ToggleCharacter("PaperDollFrame")
local pane = CharacterFrame:GetStatsPane()
assert(pane:IsVisible(), "character stats pane is not visible")
local box = pane.ScrollBox
box:FullUpdate(true)
local view = box:GetView()
print("STATS", pane:GetSize(), box:GetSize(), box:GetVisibleExtent(), view:GetExtent(), box:GetDataProviderSize(), #box:GetFrames())
for i, data in ipairs(pane.elementData) do
    if i <= 6 then print("ELEMENT", i, data.name, view:GetElementExtent(i), view:CalculateFrameExtent(i, data)) end
end
local labels = {}
box:ForEachFrame(function(row, data)
    if not data.isHeader and row:IsVisible() then
        local label, value = row.Label:GetText(), row.Value:GetText()
        print("ROW", label, value)
        assert(label and label ~= "" and value and value ~= "")
        labels[label] = true
    end
end)
local count = 0
for _ in pairs(labels) do count = count + 1 end
assert(count >= 2, "expected at least two visible stat rows with distinct labels, got " .. count)
print("VISIBLE_STATS_DONE")
"#;

#[test]
fn character_panel_allocates_visible_stat_rows() {
    let root = tempfile::tempdir().unwrap();
    let output = bounded_process::output(
        90,
        Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(root.path())
            .args(["--no-addons", "--no-saved-vars", "--exec-lua", VISIBLE_STATS, "lua-errors"]),
    )
    .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("VISIBLE_STATS_DONE"), "{stdout}\n{stderr}");
    assert!(stdout.trim_end().ends_with("[]"), "{stdout}\n{stderr}");
}

#[test]
fn character_panel_movement_speed_survives_open_close_and_updates() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("wtf")).unwrap();
    let output = bounded_process::output(
        90,
        Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(root.path().join("data/wow-sim"))
            .args([
                "--no-addons",
                "--no-saved-vars",
                "--exec-lua",
                r#"
            for cycle = 1, 2 do
                ToggleCharacter("PaperDollFrame")
                assert(CharacterFrame:IsShown(), "character panel did not open")
                assert(PaperDollFrame:IsShown(), "paper doll did not open")
                PaperDollFrame_UpdateStats()
                local pane = CharacterFrame:GetStatsPane()
                local found = false
                for _, entry in ipairs(pane.elementData) do
                    if entry.name == "MOVESPEED" then found = true end
                end
                assert(found, "movement speed missing from character stats")
                local row = CharacterStatsPane.statsFramePool:Acquire()
                PaperDollFrame_SetMovementSpeed(row, "player")
                assert(math.abs(row.runSpeed - 100) < 0.001)
                assert(math.abs(row.speed - row.runSpeed) < 0.001)
                A_Admin.SetSwimming(true)
                MovementSpeed_OnUpdate(row, 0.016)
                assert(math.abs(row.speed - row.swimSpeed) < 0.001)
                A_Admin.SetSwimming(false)
                MovementSpeed_OnUpdate(row, 0.016)
                assert(math.abs(row.speed - row.runSpeed) < 0.001)
                CharacterStatsPane.statsFramePool:Release(row)
                ToggleCharacter("PaperDollFrame")
                assert(not CharacterFrame:IsShown(), "character panel did not close")
            end
            print("CHARACTER_MOVEMENT_SPEED_DONE")
            "#,
                "lua-errors",
            ])
            .env("XDG_DATA_HOME", root.path().join("data"))
            .env("WOW_SIM_WTF_PATH", root.path().join("wtf")),
    )
    .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(
        stdout.contains("CHARACTER_MOVEMENT_SPEED_DONE"),
        "{stdout}\n{stderr}"
    );
    assert!(stdout.trim_end().ends_with("[]"), "{stdout}\n{stderr}");
}
