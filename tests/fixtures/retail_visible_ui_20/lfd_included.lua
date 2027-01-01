ToggleLFDParentFrame(); tick()
A_Admin.FireEvent('LFG_LOCK_INFO_RECEIVED'); tick()
local dice=LFDQueueFrameRandomScrollFrameChildFrame.randomList
assert(dice:IsVisible() and dice.randomID, 'no random dungeon is selected')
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
