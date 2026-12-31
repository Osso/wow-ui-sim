//! Original `Blizzard_InspectUI` on the classic clients and `PVPHonorFrame` on Mists.
#![cfg(classic_client_api)]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn assert_flow_has_no_lua_errors(label: &str, script: &str) {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    lua_error_output::assert_no_lua_errors(label, &output);
}

/// `TBC/Blizzard_InspectUI.lua` shows the frame only for an `INSPECT_READY`
/// whose GUID is `UnitGUID(InspectFrame.unit)`.
#[cfg(feature = "client-mists")]
#[test]
fn mists_inspect_opens_and_anchors_the_talent_rows() {
    assert_flow_has_no_lua_errors(
        "inspect panel",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_InspectUI"))
        InspectUnit("party1")
        C_Timer.After(0, function()
            assert(InspectFrame:IsShown(), "InspectFrame did not open for party1")
            assert(InspectNameText:GetText() == GetUnitName("party1", true), InspectNameText:GetText())
            InspectFrameTab3:Click()
            local rows = InspectTalentFrame.InspectTalents
            for tier = 2, 6 do
                local _, relativeTo = rows["tier" .. tier]:GetPoint(1)
                assert(relativeTo == rows["tier" .. (tier - 1)], "tier " .. tier .. " anchor")
            end
        end)
        "#,
    );
}

/// `Classic/InspectPaperDollFrame_Shared.lua:6` hides the ranged slot on a client without one.
#[test]
fn inspect_shows_the_ranged_slot_of_the_vanilla_clients() {
    let shown = !cfg!(feature = "client-mists");
    assert_flow_has_no_lua_errors(
        "inspect ranged slot",
        &format!(
            r#"
            assert(C_AddOns.LoadAddOn("Blizzard_InspectUI"))
            assert(InspectRangedSlot:IsShown() == {shown})
            "#
        ),
    );
}

/// `Cata/PVPFrame.xml:242-250` anchors `WinReward` to a sibling label.
#[cfg(feature = "client-mists")]
#[test]
fn mists_honor_reward_frame_anchors_to_its_label() {
    assert_flow_has_no_lua_errors(
        "honor reward anchors",
        r#"
        local info = PVPHonorFrameInfoScrollFrameChildFrameRewardsInfo
        local _, relativeTo = info.winReward:GetPoint(1)
        assert(relativeTo == info.rewardsLabel, "winReward anchor")
        "#,
    );
}

/// `Mists/InspectPVPFrame.lua:17-37` requests the honor reply and fills the
/// rated battleground and arena ratings.
#[cfg(feature = "client-mists")]
#[test]
fn mists_inspect_pvp_tab_shows_the_supplied_ratings() {
    assert_flow_has_no_lua_errors(
        "inspect pvp tab",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_InspectUI"))
        InspectUnit("party1")
        A_Admin.SetInspectRatings("party1",
            '{"1":{"rating":1700,"won":4},"4":{"rating":1500,"won":6}}')
        C_Timer.After(0, function()
            InspectFrameTab2:Click()
            assert(InspectPVPFrame:IsShown(), "PvP tab did not open")
            C_Timer.After(0, function()
                assert(HasInspectHonorData())
                assert(InspectPVPFrame.RatedBG.Rating:GetText() == "1500")
                assert(InspectPVPFrame.Arena2v2.Rating:GetText() == "1700")
                assert(InspectPVPFrame.Arena2v2.Wins:GetText() == "4")
            end)
        end)
        "#,
    );
}

/// `Classic/UnitPowerBarAlt.xml:98-132`: each counter digit anchors to the
/// digit before it, also below the unnamed `PowerBarAlt` of
/// `Classic/PartyFrameTemplates.xml:97`.
#[cfg(feature = "client-mists")]
#[test]
fn mists_power_bar_digits_anchor_to_their_own_siblings() {
    assert_flow_has_no_lua_errors(
        "power bar digits",
        r#"
        local function check(label, bar)
            for i = 2, 7 do
                local digit = bar.counterBar["digit" .. i]
                assert(digit:GetNumPoints() == 1, label .. " digit " .. i .. " has no anchor")
                local _, relativeTo = digit:GetPoint(1)
                assert(relativeTo == bar.counterBar["digit" .. (i - 1)], label .. " digit " .. i)
            end
        end
        for i = 1, 4 do
            check("party " .. i, PartyFrame["MemberFrame" .. i].PowerBarAlt)
        end
        check("boss", Boss1TargetFramePowerBarAlt)
        local template = "UnitPowerBarAltTemplate"
        check("named", CreateFrame("Frame", "DigitTestBar", UIParent, template))
        check("unnamed", CreateFrame("Frame", nil, UIParent, template))
        "#,
    );
}

/// `Vanilla/InspectHonorFrame.lua:5-75`: the Honor tab asks for the data of the inspected player and
/// fills its rows from the reply.
#[cfg(vanilla_client_api)]
#[test]
fn honor_tab_shows_the_supplied_honor_of_the_inspected_player() {
    assert_flow_has_no_lua_errors(
        "inspect honor tab",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_InspectUI"))
        A_Admin.SetInspectHonorData("party1", 7, 1, 20, 300, 41, 502, 63, 704, 8, 905, 6, 9, 0.25)
        InspectUnit("party1")
        C_Timer.After(0, function()
            assert(InspectFrame:IsShown(), "InspectFrame did not open for party1")
            assert(not HasInspectHonorData(), "no reply before the request")
            InspectFrameTab2:Click()
            assert(InspectHonorFrame:IsShown(), "Honor tab did not open")
            C_Timer.After(0, function()
                assert(HasInspectHonorData())
                local expected = {
                    CurrentHK = "7", CurrentDK = "1",
                    YesterdayHK = "20", YesterdayContribution = "300",
                    ThisWeekHK = "41", ThisWeekContribution = "502",
                    LastWeekHK = "63", LastWeekContribution = "704",
                    LifeTimeHK = "905", LifeTimeDK = "6",
                    LifeTimeRank = (GetPVPRankInfo(9)),
                }
                for row, value in pairs(expected) do
                    local shown = _G["InspectHonorFrame" .. row .. "Value"]:GetText()
                    assert(shown == value, row .. ": " .. tostring(shown))
                end
                assert(InspectHonorFrameProgressBar:GetValue() == 0.25)
            end)
        end)
        "#,
    );
}
