A_Admin.SetManualClock(100)
local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
A_Admin.SetPlayerClass(2); A_Admin.SetSpec(2); tick()
A_Admin.SetTalentRank(prerequisite,1); A_Admin.SetTalentRank(node,1)
PlayerSpellsUtil.ToggleClassTalentFrame(); tick()
local function find()
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f.nodeID==node and f.GetTooltipEntryInfo and f.OnEnter then return f end
        f=EnumerateFrames(f)
    end
    error('missing selected talent button')
end
local function hover(f)
    GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f); tick()
    assert(GameTooltip:IsVisible(), "talent tooltip visible")
    assert(GameTooltip:GetLeftLine(1):GetText()==C_Spell.GetSpellName(f:GetSpellID()), "talent tooltip title")
    local name=C_Spell.GetSpellName(f:GetSpellID())
    local text,names={},0
    for i=1,GameTooltip:NumLines() do
        local row=GameTooltip:GetLeftLine(i)
        text[#text+1]=row and row:GetText() or ''
        if text[#text]==name then names=names+1 end
    end
    assert(names==1, 'the name is only in the title: '..table.concat(text,' / '))
    return table.concat(text,'\n')
end
local function rankText(rank)
    local lines=C_TooltipInfo.GetTraitEntry(entry,rank).lines
    assert(lines[#lines].type==Enum.TooltipDataLineType.SpellDescription,'the description is the last row')
    return lines[#lines].leftText
end
local first,second=rankText(1),rankText(2)
assert(first~=second,first)
checkAmounts(first,second)
local f=find(); local n=f.nodeInfo
assert(n.canPurchaseRank and n.meetsEdgeRequirements and n.currentRank==1 and n.maxRanks==2, 'partial talent eligibility')
local info=f:GetTooltipEntryInfo()
assert(info.currEntryInfo.rank==1 and info.nextEntryInfo and info.nextEntryInfo.rank==2, 'rank preview selectors')
local text=hover(f)
assert(text:find(TALENT_BUTTON_TOOLTIP_PURCHASE_INSTRUCTIONS,1,true),text)
assert(text:find(first,1,true) and text:find(second,1,true) and text:find(TALENT_BUTTON_TOOLTIP_NEXT_RANK,1,true),text)
A_Admin.SetTalentRank(node,2); A_Admin.FireEvent("TRAIT_NODE_CHANGED",node); tick()
f=find()
info=f:GetTooltipEntryInfo()
assert(info.currEntryInfo.rank==2 and not info.nextEntryInfo and f.nodeInfo.ranksPurchased==2, "full rank preview selectors")
text=hover(f)
assert(text:find(second,1,true) and not text:find(first,1,true) and not text:find(TALENT_BUTTON_TOOLTIP_NEXT_RANK,1,true),text)
