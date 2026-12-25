#![cfg(feature = "client-mists")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

#[test]
fn mists_pvp_ui_supports_honor_battleground_and_conquest_panels() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path())
        .args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            local ok, reason = LoadAddOn("Blizzard_PVPUI")
            if ok == false then
                error("Blizzard_PVPUI failed to load: " .. tostring(reason))
            end
            if not PVPQueueFrame then
                error("PVPQueueFrame missing")
            end

            PVPQueueFrame:Show()
            PVPQueueFrame_Update(PVPQueueFrame)

            if GetNumBattlegroundTypes() < 3 then
                error("battleground list is not seeded")
            end

            HonorQueueFrame_SetType("specific")
            HonorQueueFrameSpecificList_Update()
            local specificButton = HonorQueueFrame.SpecificFrame.buttons[1]
            if not specificButton or not specificButton:IsShown() or not specificButton.bgID then
                error("specific battleground row missing")
            end

            HonorQueueFrame_SetType("bonus")
            HonorQueueFrameBonusFrame_Update()
            if not HonorQueueFrame.BonusFrame.selectedButton or not HonorQueueFrame.BonusFrame.selectedButton.bgID then
                error("bonus battleground selection missing")
            end
            local bonus = HonorQueueFrame.BonusFrame
            if bonus.WorldPVP1Button.bgID ~= 1089 or bonus.WorldPVP2Button.bgID ~= 1116 then
                error("outdoor PvP buttons do not follow the battleground list")
            end
            HonorQueueFrame_Queue(false, true)
            -- The argument is a queue slot, not a battleground ID; the first queue uses slot 1.
            local status = GetBattlefieldStatus(1)
            if status ~= "queued" then
                error("bonus battleground queue did not update status")
            end

            ConquestQueueFrame:Show()
            ConquestQueueFrame_Update(ConquestQueueFrame)
            if not ConquestQueueFrame.NoSeason:IsShown() then
                error("conquest no-season state missing")
            end
            "#,
            "lua-errors",
        ])
        )
        .expect("failed to run wow-sim");

    lua_error_output::assert_no_lua_errors("PvP panel", &output);
}

#[test]
fn mists_toggle_pvp_frame_routes_through_group_finder_without_errors() {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            r#"
            TogglePVPFrame()
            if not (PVEFrame and PVEFrame:IsShown()) then
                error("PVEFrame did not open")
            end
            if not (PVPQueueFrame and PVPQueueFrame:IsShown()) then
                error("PVPQueueFrame did not open")
            end
            if not (HonorQueueFrame and HonorQueueFrame:IsShown()) then
                error("HonorQueueFrame did not open")
            end
            "#,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    lua_error_output::assert_no_lua_errors("PvP panel", &output);
}
