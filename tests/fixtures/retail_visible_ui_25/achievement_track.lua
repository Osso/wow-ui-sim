local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick() for i=1,3 do A_Admin.AdvanceTime(.3) end end
ToggleAchievementFrame(); tick()
local kind=Enum.ContentTrackingType.Achievement
for _,id in ipairs({7,8}) do
    A_Admin.SetAchievementEarned(id,false)
    AchievementFrame_SelectAchievement(id,true); tick()
    local f=assert(AchievementFrameAchievements.ScrollBox:FindFrameByPredicate(function(_,data) return data.id==id end),'missing row '..id)
    assert(f:IsVisible() and f.Tracked:IsVisible() and f.Tracked:IsEnabled(),'bad checkbox '..id)
    assert(not f.Tracked:GetChecked() and not C_ContentTracking.IsTracking(kind,id),'already tracked '..id)
    UIErrorsFrame:Clear()
    f.Tracked:Click(); tick()
    assert(f.Tracked:GetChecked() and C_ContentTracking.IsTracking(kind,id),'not tracked '..id)
    assert(UIErrorsFrame:GetNumMessages()==0,'tracking error '..id)
    local block=assert(AchievementObjectiveTracker:GetExistingBlock(id),'no tracker block '..id)
    assert(block:IsVisible(), 'hidden tracker block '..id)
    f.Tracked:Click(); tick()
    assert(not f.Tracked:GetChecked() and not C_ContentTracking.IsTracking(kind,id),'not untracked '..id)
    -- The original selection redirects progressive achievements to the first incomplete level.
    A_Admin.SetAchievementEarned(id,true); tick()
end
