#![cfg(feature = "client-wowforever")]

#[test]
fn original_trainer_confirmation_charges_two_quotes_and_resets_ranks() {
    crate::common::forever_game_env()
        .exec(ACCEPT_WIPES)
        .unwrap();
}

const ACCEPT_WIPES: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(2)
    A_Admin.SetPlayerLevel(60)
    A_Admin.SetMoney(100000)
    A_Admin.SetGlobalObservations([[{"talentMasterInRange":true}]])
    PlayerSpellsUtil.OpenToClassTalentsTab()
    local frame = PlayerSpellsFrame.TalentsFrame
    for _, cost in ipairs({5000, 7500}) do
        local candidate
        for button in frame:EnumerateAllTalentButtons() do
            if button:IsVisible() and button:CanPurchaseRank() then candidate = button; break end
        end
        local node = assert(candidate):GetNodeID()
        local config = frame:GetConfigID()
        candidate:Click('LeftButton')
        frame.ApplyButton:Click('LeftButton')
        A_Admin.AdvanceTime(0.1)
        assert(C_Traits.GetNodeInfo(config, node).ranksPurchased > 0)
        local money = GetMoney()
        A_Admin.FireEvent('CONFIRM_TALENT_WIPE', cost, 1)
        local popup = assert(StaticPopup_FindVisible('CONFIRM_TALENT_WIPE'))
        assert(popup:IsVisible() and popup:GetButton1():IsEnabled())
        popup:GetButton1():Click('LeftButton')
        assert(not popup:IsVisible() and GetMoney() == money - cost)
        assert(C_Traits.GetNodeInfo(config, node).ranksPurchased == 0)
        assert(not C_Traits.ConfigHasStagedChanges(config))
    end
"#;
