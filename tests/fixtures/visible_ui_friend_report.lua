A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.2) end
local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetPlayerBattleNetInfo('Audit#1234', 42, nil, nil, nil, nil, nil, true, true)
A_Admin.FireEvent('BN_CONNECTED')
local function menuRow(text)
    local button = EnumerateFrames()
    while button do
        if button:IsObjectType('Button') and button:IsVisible() then
            if button:GetText() == text then return button end
            for _, region in ipairs({button:GetRegions()}) do
                if region:IsObjectType('FontString') and region:IsVisible() and region:GetText() == text then return button end
            end
        end
        button = EnumerateFrames(button)
    end
end
local function requestButton()
    if not isForever then
        SocialUIControl.OpenToTab(SocialUITabType.FriendRequests)
        tick()
        local view = assert(SocialUIFrame.FriendRequestsList)
        assert(view:IsVisible(), 'Retail Friend Requests tab was not shown')
        local row = view.ScrollBox:FindFrameByPredicate(function(_, frame)
            return frame.DeclineButton and frame.DeclineButton:IsVisible()
        end)
        return assert(row, 'Retail Friend Requests row missing').DeclineButton
    end
    ToggleFriendsFrame(1)
    tick()
    if GetCVarBool('friendInvitesCollapsed') then FriendsListFrame_ToggleInvites(); tick() end
    local row = FriendsListFrame.ScrollBox:FindFrameByPredicate(function(_, frame)
        return frame.buttonType == FRIENDS_BUTTON_TYPE_INVITE and frame.id == 1
    end)
    return assert(row).DeclineButton
end
for index, sample in ipairs({
    {'Audit Sender', Enum.ReportMajorCategory.InappropriateCommunication, REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_COMMUNICATION},
    {'Audit Second', Enum.ReportMajorCategory.InappropriateName, REPORTING_MAJOR_CATEGORY_INAPPROPRIATE_NAME},
}) do
    A_Admin.SetBattleNetFriendInvite(1, 90 + index, sample[1], 'AuditSender#1234', 1, 1760000091)
    if index == 2 then A_Admin.SetReportMajorCategories(Enum.ReportType.Friend, sample[2]) end
    A_Admin.FireEvent('BN_FRIEND_INVITE_LIST_INITIALIZED')
    tick()
    assert(BNGetNumFriendInvites() == 1)
    local button = requestButton()
    assert(button:IsVisible() and button:IsEnabled())
    button:OpenMenu()
    tick()
    assert(menuRow(REPORT_PLAYER), REPORT_PLAYER):Click()
    tick()
    assert(ReportFrame:IsVisible() and ReportFrame.ReportString:GetText():find(sample[1], 1, true))
    local dropdown = ReportFrame.ReportingMajorCategoryDropdown
    assert(dropdown:IsVisible() and dropdown:IsEnabled())
    dropdown:OpenMenu()
    assert(menuRow(sample[3]), sample[3])
    dropdown:CloseMenu()
    ReportFrame:Hide()
    if isForever then ToggleFriendsFrame(1) end
    tick()
end
