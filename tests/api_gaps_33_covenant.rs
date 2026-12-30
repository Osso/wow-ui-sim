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

#[test]
fn covenants_without_progress_have_the_levels_of_the_table() {
    let expected = if cfg!(feature = "client-retail") {
        80
    } else {
        0
    };
    let env = WowLuaEnv::new().unwrap();
    let count: i32 = env
        .eval("return #C_CovenantSanctumUI.GetRenownLevels(3)")
        .unwrap();
    assert_eq!(count, expected);
    #[cfg(feature = "client-retail")]
    env.exec(
        r#"
        local levels = C_CovenantSanctumUI.GetRenownLevels(3)
        local milestone, capstone = levels[22], levels[3]
        assert(milestone.level == 22 and milestone.locked and milestone.isMilestone)
        assert(not milestone.isCapstone and capstone.isCapstone and not capstone.isMilestone)
        assert(not levels[1].isMilestone and not levels[1].isCapstone)
    "#,
    )
    .unwrap();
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
    assert(#C_CovenantSanctumUI.GetRenownLevels(5) == 0)
"#;
