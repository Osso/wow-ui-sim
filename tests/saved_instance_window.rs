//! The raid information window of the clients before Retail 12.1.5 shows the saved locks.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const SUPPLY: &str = r##"
    A_Admin.SetSavedInstances({
        instances = {{
            name = "Molten Core", instanceID = 4021, reset = 172800, difficultyID = DIFFICULTY,
            locked = true, extended = false, extendDisabled = false, isRaid = true,
            maxPlayers = 25, mapID = 409,
            encounters = {
                {name = "Lucifron", texture = 0, isKilled = true},
                {name = "Magmadar", texture = 0, isKilled = false},
            },
        }},
        worldBosses = {{name = "Galleon", id = 1, reset = 86400}},
    })
    local info = {GetSavedInstanceInfo(1)}
    assert(select("#", GetSavedInstanceInfo(1)) == 14, "value count")
    assert(info[1] == "Molten Core" and info[2] == 4021 and info[3] == 172800, "identity")
    assert(info[8] == true and info[9] == 25, "raid size")
    assert(info[10] == EXPECTED, "difficulty name " .. tostring(info[10]))
    assert(info[11] == 2 and info[12] == 1, "encounter counts")
    assert(GetNumSavedWorldBosses() == 1 and GetSavedWorldBossInfo(1) == "Galleon", "world boss")
    SetSavedInstanceExtend(1, true)
    assert(select(6, GetSavedInstanceInfo(1)) == true, "extended")
    SetSavedInstanceExtend(1, false)
"##;

fn supplied_env(difficulty: &str) -> WowLuaEnv {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(&format!("{difficulty}\n{SUPPLY}")).unwrap();
    env
}

#[cfg(classic_client_api)]
#[test]
fn raid_window_shows_the_name_and_difficulty_of_a_lock() {
    let env = supplied_env("DIFFICULTY = 9; EXPECTED = assert(GetDifficultyInfo(9))");
    env.exec(
        r#"
        RaidInfoFrame:Show()
        RaidInfoFrame:UpdateRaids()
        local button = RaidInfoFrame.ScrollBox:FindFrameByPredicate(function(_, element)
            return element.isInstance and element.index == 1
        end)
        assert(button, "a row for the lock")
        assert((button.Name or button.name):GetText() == "Molten Core", "row name")
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn raid_window_shows_the_difficulty_and_extends_a_lock() {
    let env = supplied_env("DIFFICULTY = 2; EXPECTED = RAID_DIFFICULTY2");
    env.exec(
        r#"
        RaidInfoFrame:Show()
        RaidInfoFrame_Update()
        local row = RaidInfoScrollFrame.buttons[1]
        assert(row:IsShown() and row.name:GetText() == "Molten Core", "row name")
        assert(row.difficulty:GetText() == RAID_DIFFICULTY2, "row difficulty")
        RaidInfoInstance_OnClick(row)
        RaidInfoExtendButton_OnClick(RaidInfoExtendButton)
        assert(row.extended:IsShown(), "extended mark")
        "#,
    )
    .unwrap();
}
