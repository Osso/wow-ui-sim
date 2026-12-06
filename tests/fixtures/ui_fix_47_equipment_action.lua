local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100); A_Admin.SetPlayerClass(8)
local function tick() A_Admin.AdvanceTime(.4) end
local function hover(frame, name)
    assert(frame and frame:IsVisible(), 'hover target not visible')
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(frame)
    assert(frame:GetScript('OnEnter'))(frame, true); tick()
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>0, name .. ' tooltip hidden')
    assert(GameTooltip:GetLeftLine(1):GetText()==name, name .. ' tooltip title')
end
ToggleCharacter('PaperDollFrame'); tick()
local pane = PaperDollFrame.EquipmentManagerPane
-- The Camelot pane has a fixed NewSet button; Retail has a scroll-box row.
if auditForever then PaperDollSidebarTab2:Click() else PaperDollSidebarTab3:Click() end
tick(); assert(pane:IsVisible())
local names={'Audit Gear','Audit Travel'}
for _,name in ipairs(names) do
    local button=auditForever and pane.NewSet or nil
    if not button then
        for _,f in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
            if f:IsVisible() and f:IsObjectType('Button') and not f.setID then button=f;break end
        end
    end
    assert(button and button:IsVisible() and button:IsEnabled()); button:Click(); tick()
    local editor=GearManagerPopupFrame
    assert(editor:IsVisible()); editor.BorderBox.IconSelectorEditBox:SetText(name); tick()
    local okay=editor.BorderBox.OkayButton; assert(okay:IsEnabled()); okay:Click(); tick()
    assert(not editor:IsVisible() and C_EquipmentSet.GetEquipmentSetID(name))
end
local name=names[auditIndex]
local id=assert(C_EquipmentSet.GetEquipmentSetID(name))
local row
for _,button in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
    if button:IsVisible() and button.setID==id then row=button;break end
end
assert(row); hover(row,name)
function AuditEquipmentActionHover()
    local a=ActionButton12
    if not auditForever then
        A_Admin.ClearActionSlot(12); tick(); assert(not HasAction(a.action))
        row:GetScript('OnDragStart')(row); assert(GetCursorInfo()=='equipmentset')
        a:GetScript('OnReceiveDrag')(a); tick()
    end
    local kind,actionID=GetActionInfo(a.action)
    assert(kind=='equipmentset' and actionID==id and GetCursorInfo()==nil, 'selected equipment action')
    hover(a,name)
    local data=assert(GameTooltip:GetPrimaryTooltipData())
    assert(data.id==id and data.type==Enum.TooltipDataType.EquipmentSet, 'equipment action tooltip identity')
    if auditForever then
        A_Admin.SetActionSlot(12,133); tick(); hover(a,'Fireball')
    else
        A_Admin.SetActionSlot(12,19750); tick(); hover(a,'Flash of Light')
    end
end
