A_Admin.SetPlayerClass(8)
ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.4)
PaperDollSidebarTab2:Click(); A_Admin.AdvanceTime(.4)
local pane=PaperDollFrame.EquipmentManagerPane
assert(pane:IsVisible() and pane.NewSet:IsEnabled())
for _,name in ipairs({'Audit Gear','Audit Travel'}) do
    pane.NewSet:Click(); A_Admin.AdvanceTime(.4)
    local editor=GearManagerPopupFrame
    assert(editor:IsVisible())
    editor.BorderBox.IconSelectorEditBox:SetText(name); A_Admin.AdvanceTime(.4)
    local ok=editor.BorderBox.OkayButton; assert(ok:IsEnabled()); ok:Click(); A_Admin.AdvanceTime(.4)
    assert(not editor:IsVisible() and C_EquipmentSet.GetEquipmentSetID(name))
end
assert(C_EquipmentSet.GetNumEquipmentSets()==2)
function AuditEquipmentIconPoint(name)
    local id=assert(C_EquipmentSet.GetEquipmentSetID(name))
    for _,row in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do
        if row:IsVisible() and row.setID==id then
            assert(row.text:GetText()==name)
            local x,y=row.icon:GetCenter()
            return x,1200-y
        end
    end
    error('missing row '..name)
end
