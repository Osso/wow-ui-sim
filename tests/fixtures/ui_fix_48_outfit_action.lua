local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.4) end
local function hover(frame, name)
    assert(frame:IsVisible(), 'hover target not visible')
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(frame)
    assert(frame:GetScript('OnEnter'))(frame, true); tick()
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>0, name..' tooltip hidden')
    assert(GameTooltip:GetLeftLine(1):GetText()==name, name..' tooltip title')
end
local names = {'Audit Dawn', 'Audit Dusk'}
local api = C_TransmogOutfitInfo
if auditForever then A_Admin.SetUnlockedOutfitSlots(2, 2) end
api.AddNewOutfit(names[1], 135771); api.AddNewOutfit(names[2], 135920)
local name = names[auditIndex]
local id = assert(api.GetOutfitInfoByName(name)).outfitID
if not auditForever then A_Admin.SetTransmogAvailability(true) end
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Transmogrifier); tick()
local panel = TransmogFrame
assert(panel:IsVisible())
local row
panel.OutfitCollection.OutfitList.ScrollBox:ForEachFrame(function(f)
    local e = f:GetElementData()
    if e and e.outfitID==id and f:IsVisible() then row=f end
end)
assert(row and row.OutfitIcon:IsVisible())
hover(row.OutfitIcon, name)
local direct = assert(C_TooltipInfo.GetOutfit(id))
assert(direct.id==id and direct.lines[1].leftText==name)
local button = ActionButton12
A_Admin.ClearActionSlot(button.action); tick()
assert(button:IsVisible() and not HasAction(button.action))
row.OutfitIcon:GetScript('OnDragStart')(row.OutfitIcon)
local kind, cursorID = GetCursorInfo()
-- Forever's legacy cursor projection is distinct from its action type.
assert(kind==(auditForever and 'transmogoutfit' or 'outfit') and cursorID==id)
button:GetScript('OnReceiveDrag')(button); tick()
local kind, actionID = GetActionInfo(button.action)
assert(HasAction(button.action) and kind=='outfit' and actionID==id and GetCursorInfo()==nil)
HideUIPanel(panel); tick()
hover(button, name)
local data = assert(GameTooltip:GetPrimaryTooltipData())
assert(data.id==id and data.type==direct.type)
assert(C_TooltipInfo.GetAction(button.action).lines[1].leftText==name)
