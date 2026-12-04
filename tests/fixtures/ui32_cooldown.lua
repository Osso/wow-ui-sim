local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.FireEvent('COOLDOWN_VIEWER_DATA_LOADED')
CooldownViewerSettings:ShowUIPanel(false); A_Admin.AdvanceTime(.3)
local manager=CooldownViewerSettings:GetLayoutManager()
local previousData=C_CooldownViewer.GetLayoutData()
local previousID=manager:GetActiveLayoutID()
for _,name in ipairs({'Audit layout','Alternate Layout'}) do
    CooldownViewerSettings.LayoutDropdown:OpenMenu()
    local f=EnumerateFrames(); local choice
    while f do
        if f:IsVisible() and f:IsObjectType('Button') then
            for _,v in ipairs({f:GetRegions()}) do
                if v:IsObjectType('FontString') and v:GetText() and v:GetText():find('New Layout',1,true) then choice=f end
            end
        end
        f=EnumerateFrames(f)
    end
    assert(choice and choice:IsEnabled()); choice:Click()
    local dialog=CooldownViewerLayoutDialog; assert(dialog:IsVisible())
    local eb=dialog:GetEditBox(); eb:SetFocus(); eb:SetText(name)
    eb:GetScript('OnTextChanged')(eb,true); A_Admin.AdvanceTime(.2)
    local b=dialog:GetAcceptButton(); assert(b:IsEnabled()); b:Click(); A_Admin.AdvanceTime(.2)
    assert(not dialog:IsShown() and not manager:HasPendingChanges())
    local id=assert(manager:GetActiveLayoutID()); assert(id~=previousID)
    local data=C_CooldownViewer.GetLayoutData(); assert(#data>0 and data~=previousData)
    previousID,previousData=id,data
end
