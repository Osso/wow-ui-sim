ToggleLFDParentFrame(); tick()
A_Admin.FireEvent('LFG_LOCK_INFO_RECEIVED')
A_Admin.FireEvent('LFG_UPDATE_RANDOM_INFO'); tick() -- the lock reply sends both; the stock frame selects a queue on the second
local dice=LFDQueueFrameRandomScrollFrameChildFrame.randomList
assert(dice:IsVisible() and dice.randomID, 'the selected queue is '..tostring(LFDQueueFrame.type))
local function tooltip()
    dice:GetScript('OnEnter')(dice); tick()
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>1, 'tooltip lines '..GameTooltip:NumLines())
    local lines={}
    for i=1,GameTooltip:NumLines() do lines[#lines+1]=_G['GameTooltipTextLeft'..i]:GetText() or '' end
    dice:GetScript('OnLeave')(dice)
    return table.concat(lines,'\n')
end
A_Admin.SetLFDRandomMembers(dice.randomID)
local empty=tooltip()
assert(empty:find(INCLUDED_DUNGEONS_EMPTY,1,true), empty)
A_Admin.SetLFDRandomMembers(dice.randomID,2604,2693)
local text=tooltip()
assert(text:find((GetLFGDungeonInfo(2604)),1,true) and text:find((GetLFGDungeonInfo(2693)),1,true), text)
