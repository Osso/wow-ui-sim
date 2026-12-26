-- Returns the click state and the disabled tooltip of the stock guild finder entry.
CommunitiesFrame:Show()
CommunitiesFrame:SetDisplayMode(COMMUNITIES_FRAME_DISPLAY_MODES.CHAT)
CommunitiesFrame.CommunitiesList:Update()
local entry
CommunitiesFrame.CommunitiesList.ScrollBox:ForEachFrame(function(frame, elementData)
    if elementData.setGuildFinder then entry = frame end
end)
assert(entry, "the communities list must show the guild finder entry")
entry:Click("LeftButton")
local opened = CommunitiesFrame:GetDisplayMode() == COMMUNITIES_FRAME_DISPLAY_MODES.GUILD_FINDER
    and CommunitiesFrame.GuildFinderFrame:IsShown()
return opened, entry.disabledTooltip
