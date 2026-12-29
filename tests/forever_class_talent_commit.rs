#![cfg(feature = "client-wowforever")]

#[test]
fn original_apply_commits_two_distinct_talent_purchases() {
    crate::common::forever_game_env()
        .exec(APPLY_TALENTS)
        .unwrap();
}

const APPLY_TALENTS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(2)
    A_Admin.SetPlayerLevel(60)
    PlayerSpellsUtil.OpenToClassTalentsTab()
    local frame = PlayerSpellsFrame.TalentsFrame
    local config = frame:GetConfigID()
    local priorNode
    for i = 1, 2 do
        local candidate
        for button in frame:EnumerateAllTalentButtons() do
            if button:IsVisible() and button:GetNodeID() ~= priorNode and button:CanPurchaseRank() then
                candidate = button
                break
            end
        end
        assert(candidate, 'no distinct purchase-ready node')
        local node = candidate:GetNodeID()
        local old = candidate:GetNodeInfo().ranksPurchased
        local entry = C_Traits.GetEntryInfo(config, candidate:GetNodeInfo().entryIDs[1])
        local spell = C_Traits.GetDefinitionInfo(entry.definitionID).spellID
        assert(old > 0 or not C_SpellBook.IsSpellKnown(spell), 'known before the purchase')
        candidate:Click('LeftButton')
        A_Admin.AdvanceTime(0.5)
        assert(frame.ApplyButton:IsEnabled() and C_Traits.ConfigHasStagedChanges(config))
        assert(old > 0 or not C_SpellBook.IsSpellKnown(spell), 'a staged rank gives no spell')
        frame.ApplyButton:Click('LeftButton')
        A_Admin.AdvanceTime(0.1)
        assert(not frame:IsCommitInProgress(), 'original frame did not complete the commit')
        assert(not frame.ApplyButton:IsEnabled() and not C_Traits.ConfigHasStagedChanges(config))
        assert(C_Traits.GetNodeInfo(config, node).ranksPurchased == old + 1)
        assert(C_SpellBook.IsSpellKnown(spell), 'spell of the committed talent')
        priorNode = node
    end
"#;
