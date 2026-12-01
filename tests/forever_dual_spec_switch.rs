#![cfg(feature = "client-wowforever")]

#[test]
fn original_secondary_tab_switches_between_two_supplied_config_pairs() {
    for secondary in [71001, 71002] {
        let env = crate::common::forever_game_env();
        env.exec(&DUAL_SPEC.replace("SECONDARY_CONFIG", &secondary.to_string()))
            .unwrap();
    }
}

const DUAL_SPEC: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(2)
    A_Admin.SetPlayerLevel(60)
    PlayerSpellsUtil.OpenToClassTalentsTab()
    local frame = PlayerSpellsFrame.TalentsFrame
    local secondary = frame.TabSystem:GetTabButton(frame.secondarySpecTabID)
    local primary = frame.TabSystem:GetTabButton(frame.primarySpecTabID)
    local activate = frame.ActiveSpec.ActivateButton
    assert(not secondary:IsEnabled(), 'the unsupplied group must stay locked')
    local primaryConfig = frame:GetConfigID()
    A_Admin.SetSecondarySpecConfig(SECONDARY_CONFIG)
    assert(secondary:IsVisible() and secondary:IsEnabled())
    secondary:Click('LeftButton')
    assert(frame:GetConfigID() == SECONDARY_CONFIG and activate:IsVisible())
    assert(C_SpecializationInfo.GetActiveSpecGroup() == 1)
    activate:Click('LeftButton')
    A_Admin.AdvanceTime(0.1)
    assert(C_SpecializationInfo.GetActiveSpecGroup() == 2)
    assert(C_ClassTalents.GetActiveConfigID() == SECONDARY_CONFIG)
    assert(frame.ActiveSpec.ActiveLabel:IsVisible() and not activate:IsShown())
    primary:Click('LeftButton')
    assert(activate:IsVisible())
    activate:Click('LeftButton')
    A_Admin.AdvanceTime(0.1)
    assert(C_SpecializationInfo.GetActiveSpecGroup() == 1)
    assert(C_ClassTalents.GetActiveConfigID() == primaryConfig)
    assert(frame.ActiveSpec.ActiveLabel:IsVisible() and not activate:IsShown())
"#;
