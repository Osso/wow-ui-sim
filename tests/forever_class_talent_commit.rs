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

#[test]
fn class_talents_are_inside_the_window_at_zoom_1() {
    crate::common::forever_game_env()
        .exec(CHECK_CLASS_CANVASES)
        .unwrap();
}

const CHECK_CLASS_CANVASES: &str = r#"
    local function edges(region)
        local left, bottom, width, height = region:GetRect()
        local scale = region:GetEffectiveScale()
        return left * scale, bottom * scale, (left + width) * scale, (bottom + height) * scale
    end
    local function open(class, tree)
        A_Admin.SetPlayerClass(class)
        PlayerSpellsUtil.OpenToClassTalentsTab()
        local frame = PlayerSpellsFrame.TalentsFrame
        assert(frame:GetTalentTreeID() == tree, 'the window shows another tree')
        assert(frame:GetZoomLevel() == 1, 'zoom ' .. frame:GetZoomLevel())
        local left, bottom, right, top = edges(frame.ButtonsParent)
        local inside, outside = 0, {}
        for button in frame:EnumerateAllTalentButtons() do
            if button:IsVisible() and button:GetParent() == frame.ButtonsParent then
                local l, b, r, t = edges(button)
                if l >= left - 1 and r <= right + 1 and b >= bottom - 1 and t <= top + 1 then
                    inside = inside + 1
                else
                    outside[#outside + 1] = button:GetNodeID()
                end
            end
        end
        assert(inside >= 40, 'talents inside: ' .. inside)
        table.sort(outside)
        return frame:GetConfigID(), table.concat(outside, ',')
    end
    local paladin, paladinOutside = open(2, 1100)
    local mage, mageOutside = open(8, 1112)
    assert(paladin ~= mage)
    assert(paladinOutside == '' and mageOutside == '', paladinOutside .. '/' .. mageOutside)
    local _, hunterOutside = open(3, 1091)
    -- The client table has these two nodes far outside the grid.
    assert(hunterOutside == '104982,105003', hunterOutside)
"#;

/// The buttons learn from the events that a row opens or closes (clean room answer 506).
#[test]
fn clicked_points_open_and_close_the_rows_of_their_talent_tree() {
    crate::common::forever_game_env()
        .exec(ROWS_BY_CLICKS)
        .unwrap();
}

const ROWS_BY_CLICKS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(2)
    A_Admin.SetPlayerLevel(60)
    PlayerSpellsUtil.OpenToClassTalentsTab()
    A_Admin.AdvanceTime(0.1)
    local frame = PlayerSpellsFrame.TalentsFrame

    -- The first of the three trees; each row has one height.
    local rows, heights = {}, {}
    for button in frame:EnumerateAllTalentButtons() do
        local info = button:GetNodeInfo()
        if button:IsVisible() and info.posX < 4000 then
            if not rows[info.posY] then
                rows[info.posY] = {}
                table.insert(heights, info.posY)
            end
            table.insert(rows[info.posY], button)
        end
    end
    table.sort(heights)
    local function row(index) return rows[heights[index]] end
    local function can_buy(index)
        for _, button in ipairs(row(index)) do
            if button:CanPurchaseRank() then return button end
        end
    end
    local function click(button, mouse)
        button:Click(mouse)
        A_Admin.AdvanceTime(0.1)
    end
    local function check_closed(index, points)
        assert(not can_buy(index), 'row ' .. index .. ' is open at ' .. points .. ' points')
    end

    local last
    for index = 1, 2 do
        for point = 1, 5 do
            check_closed(index + 1, (index - 1) * 5 + point - 1)
            last = assert(can_buy(index), 'row ' .. index .. ' has no talent to buy')
            click(last, 'LeftButton')
        end
        assert(can_buy(index + 1), 'row ' .. index + 1 .. ' is closed at ' .. index * 5 .. ' points')
    end
    check_closed(4, 10)

    click(last, 'RightButton')
    check_closed(3, 9)
    click(assert(can_buy(2)), 'LeftButton')
    assert(can_buy(3), 'row 3 stays closed at 10 points')
"#;
