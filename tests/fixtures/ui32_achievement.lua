assert(C_AchievementInfo.IsGuildAchievement(4860) and C_AchievementInfo.IsGuildAchievement(4861))
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.SetContentTrackingCatalog(([[{"trackables":[{"trackableType":2,"trackableID":%d,"targetType":0,"targetID":%d,"title":"Achievement","objectiveText":"Earn reputations","objectivePlainText":"Earn reputations","waypointText":"","waypoints":[]}],"encounters":[]}]]):format(id,id))
ToggleAchievementFrame()
AchievementFrame_SelectAchievement(id,true)
A_Admin.AdvanceTime(.3)
local row=assert(AchievementFrameAchievements.ScrollBox:FindFrameByPredicate(function(_,d) return d.id==id end))
assert(row:IsVisible() and row.Tracked:IsVisible() and row.Tracked:IsEnabled())
row.Tracked:Click()
A_Admin.FireEvent('CONTENT_TRACKING_UPDATE',Enum.ContentTrackingType.Achievement,id,true)
A_Admin.AdvanceTime(.5)
HideUIPanel(AchievementFrame)
local block=assert(AchievementObjectiveTracker:GetExistingBlock(id))
assert(block.HeaderButton:IsVisible() and block.HeaderButton:IsEnabled())
block.HeaderButton:Click('RightButton')
local frame=EnumerateFrames(); local choice
while frame do
    if frame:IsVisible() and frame:IsObjectType('Button') then
        if frame:GetText()==OBJECTIVES_VIEW_ACHIEVEMENT then choice=frame end
        for _,region in ipairs({frame:GetRegions()}) do
            if region:IsObjectType('FontString') and region:GetText()==OBJECTIVES_VIEW_ACHIEVEMENT then choice=frame end
        end
    end
    frame=EnumerateFrames(frame)
end
assert(choice and choice:IsEnabled() and not AchievementFrame:IsShown())
choice:Click()
assert(AchievementFrame:IsShown() and not C_AchievementInfo.IsGuildAchievement(id))
