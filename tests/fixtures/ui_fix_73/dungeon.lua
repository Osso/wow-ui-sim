A_Admin.SetManualClock(100)
local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local function tick() A_Admin.AdvanceTime(.4) end
tick()
PVEFrame_ToggleFrame('GroupFinderFrame',LFDParentFrame); tick()
A_Admin.SetPlayerLevel(80); A_Admin.SetLfgQueuePopDelay(0)
SetLFGRoles(false,false,false,true); ClearAllLFGDungeons(LE_LFG_CATEGORY_LFD)
SetLFGDungeon(LE_LFG_CATEGORY_LFD,dungeon); JoinLFG(LE_LFG_CATEGORY_LFD); tick()
assert(LFGDungeonReadyPopup:IsVisible())
local f=LFGDungeonReadyDialogInstanceInfoFrame
assert(f:IsVisible() and f.name:GetText()==dungeonName)
assert(f.statusText:GetText()==string.format(BOSSES_KILLED,killed,#bosses), f.statusText:GetText())
GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f); tick()
assert(GameTooltip:IsVisible() and GameTooltip:NumLines()==#bosses+1)
for i,boss in ipairs(bosses) do
    local name,texture,isKilled,flag=GetLFGProposalEncounter(i)
    assert(name==boss[1] and texture==nil and isKilled==boss[2] and flag==false)
    assert(GameTooltip:GetLeftLine(i+1):GetText()==boss[1])
    assert(_G['GameTooltipTextRight'..(i+1)]:GetText()==(boss[2] and BOSS_DEAD or BOSS_ALIVE))
end
local a,b,c,d=GetLFGProposalEncounter(#bosses+1)
assert(select("#",GetLFGProposalEncounter(#bosses+1))==4 and a==nil and b==nil and c==nil and d==nil, "exhausted proposal tuple")
RejectProposal(); tick(); assert(not LFGDungeonReadyPopup:IsVisible())
assert(select('#',GetLFGProposal())==0)
