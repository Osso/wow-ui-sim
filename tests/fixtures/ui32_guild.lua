A_Admin.SetManualClock(100)
ToggleGuildFrame(); A_Admin.AdvanceTime(.3)
CommunitiesFrame.GuildInfoTab:Click(); A_Admin.AdvanceTime(.3)
local b=CommunitiesFrame.GuildDetailsFrame.News.SetFiltersButton; assert(b:IsEnabled())
local pane=CommunitiesGuildNewsFiltersFrame
for _,key in ipairs({'EpicItemLooted','LegendaryItemLooted'}) do
    b:Click(); assert(pane:IsVisible())
    local checkbox=pane[key]; assert(checkbox:IsVisible() and checkbox:GetChecked())
    checkbox:Click(); assert(not checkbox:GetChecked())
    pane.CloseButton:Click(); b:Click(); assert(not checkbox:GetChecked())
    checkbox:Click(); pane.CloseButton:Click(); b:Click(); assert(checkbox:GetChecked())
    pane.CloseButton:Click()
end
