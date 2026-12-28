#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::{
    load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;

fn original_covenant(roots: &[&str]) -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &ui, roots, &[]);
    env
}

#[test]
fn renown_button_and_rewards_follow_covenant_progression() {
    let env = original_covenant(&["Blizzard_LandingSoulbinds"]);
    env.exec(RENOWN).unwrap();
}

#[test]
fn covenant_reward_toast_uses_supplied_level_rows() {
    let env = original_covenant(&["Blizzard_CovenantToasts"]);
    env.exec(REWARDS).unwrap();
}

const REWARDS: &str = r#"
    A_Admin.SetCovenantRenownRewards(1, 2, {{uiOrder=1, name='First Reward', icon=132261, toastDescription='First unlock'}})
    A_Admin.SetCovenantRenownRewards(1, 3, {{uiOrder=1, name='Second Reward', icon=132262, toastDescription='Second unlock'}})
    CovenantRenownToast:SetupRewardVisuals(1, 2)
    assert(CovenantRenownToast.RewardDescription:GetText() == 'First unlock')
    assert(CovenantRenownToast.RewardIcon:IsShown())
    CovenantRenownToast:SetupRewardVisuals(1, 3)
    assert(CovenantRenownToast.RewardDescription:GetText() == 'Second unlock')
    CovenantRenownToast:SetupRewardVisuals(1, 4)
    assert(not CovenantRenownToast.RewardIcon:IsShown())
    assert(CovenantRenownToast.RewardDescription:GetText() == nil)
"#;

const RENOWN: &str = r#"
    local button = CreateFromMixins(LandingPageRenownButtonMixin)
    button.Renown = UIParent:CreateFontString()
    button:UpdateRenownLevel()
    assert(button.Renown:GetText() == '0')
    local levels = {{level=1,locked=false,isMilestone=false,isCapstone=false},{level=2,locked=true,isMilestone=true,isCapstone=true}}
    A_Admin.SetCovenantRenown(1, 1, levels, false, true)
    button:UpdateRenownLevel()
    assert(button.Renown:GetText() == '1')
    assert(not C_CovenantSanctumUI.HasMaximumRenown() and C_CovenantSanctumUI.IsPlayerInRenownCatchUpMode())
    assert(not C_CovenantSanctumUI.IsWeeklyRenownCapped())
    local rows = C_CovenantSanctumUI.GetRenownLevels(1)
    assert(#rows == 2 and rows[2].locked and rows[2].isMilestone)
    local event = CreateFrame('Frame')
    event:RegisterEvent('COVENANT_RENOWN_CATCH_UP_STATE_UPDATE')
    local received = 0
    event:SetScript('OnEvent', function() received=received+1 end)
    C_CovenantSanctumUI.RequestCatchUpState()
    assert(received == 1)
    levels[2].locked = false
    A_Admin.SetCovenantRenown(1, 2, levels, true, false)
    button:UpdateRenownLevel()
    assert(button.Renown:GetText() == '2')
    assert(C_CovenantSanctumUI.HasMaximumRenown() and not C_CovenantSanctumUI.IsPlayerInRenownCatchUpMode())
    assert(C_CovenantSanctumUI.IsWeeklyRenownCapped())
    assert(not C_CovenantSanctumUI.GetRenownLevels(1)[2].locked)
    assert(#C_CovenantSanctumUI.GetRenownLevels(999999) == 0)
"#;

/// Clean-room 413 and 416: the levels of the client table RenownRewards. The current level is 1
/// without data, and the supplied level of another covenant counts too.
#[test]
fn renown_levels_come_from_the_client_table() {
    let (covenant, count, without_row) = if cfg!(feature = "client-wowforever") {
        (46, 13, 11)
    } else {
        (1, 79, 4)
    };
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        local rows = C_CovenantSanctumUI.GetRenownLevels({covenant})
        assert(#rows == {count}, #rows)
        local previous = 0
        for _, row in ipairs(rows) do
            assert(row.level > previous and row.level ~= {without_row}, row.level)
            assert(row.locked == (row.level > 1), "the current level is 1 without data")
            assert(type(row.isMilestone) == "boolean" and type(row.isCapstone) == "boolean")
            previous = row.level
        end
        if {covenant} == 1 then
            local first, last = rows[1], rows[#rows]
            assert(not first.isMilestone and not first.isCapstone)
            assert(last.level == 80 and last.isMilestone and not last.isCapstone)
        end
        local supplied = {{}}
        for level = 1, 6 do
            supplied[level] = {{level=level, locked=level>5, isMilestone=false, isCapstone=false}}
        end
        A_Admin.SetCovenantRenown(999999, 5, supplied, false, false)
        for _, row in ipairs(C_CovenantSanctumUI.GetRenownLevels({covenant})) do
            assert(row.locked == (row.level > 5), row.level)
        end
        "#
    ))
    .unwrap();
}
