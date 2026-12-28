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
        candidate:Click('LeftButton')
        A_Admin.AdvanceTime(0.5)
        assert(frame.ApplyButton:IsEnabled() and C_Traits.ConfigHasStagedChanges(config))
        frame.ApplyButton:Click('LeftButton')
        A_Admin.AdvanceTime(0.1)
        assert(not frame:IsCommitInProgress(), 'original frame did not complete the commit')
        assert(not frame.ApplyButton:IsEnabled() and not C_Traits.ConfigHasStagedChanges(config))
        assert(C_Traits.GetNodeInfo(config, node).ranksPurchased == old + 1)
        priorNode = node
    end
"#;

#[test]
fn talent_arrow_starts_at_the_prerequisite_and_its_head_stands_at_the_unlocked_talent() {
    crate::common::forever_game_env()
        .exec(ARROW_DIRECTION)
        .unwrap();
}

const ARROW_DIRECTION: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(2)
    PlayerSpellsUtil.OpenToClassTalentsTab()
    A_Admin.AdvanceTime(0.1)
    local frame = PlayerSpellsFrame.TalentsFrame
    local children = {}
    for edge in frame.edgePool:EnumerateActive() do
        if edge:GetStartButton():GetNodeID() == 105323 then
            local child = edge:GetEndButton()
            children[#children + 1] = child:GetNodeID()
            local _, relativeTo = edge.ArrowHead:GetPoint(1)
            assert(relativeTo == child, 'the arrowhead does not stand at the unlocked talent')
        end
    end
    table.sort(children)
    assert(table.concat(children, ' ') == '105320 105324', table.concat(children, ' '))
"#;
