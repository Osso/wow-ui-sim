A_Admin.SetManualClock(100)
A_Admin.SetCovenantRenown(1,1,{{level=1,locked=false,isMilestone=false,isCapstone=false}},false,false)
local viewer
for _, allowed in ipairs({false,true}) do
    local fields = '"canModify":' .. tostring(allowed) .. ',"conduitCollectionCount":4,"activatableIds":[2],"specAssignments":{"1":[1486],"2":[1482]}'
    SupplySocketSnapshot(nil,false,fields,116)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Soulbind)
    viewer=assert(SoulbindViewer)
    assert(viewer:IsVisible())
    local node=assert(viewer.Tree.nodeFrames[501])
    node:Click('RightButton')
    assert(viewer.CommitConduitsButton:IsShown()==allowed)
    if allowed then
        assert(viewer:HandleEscape())
        StaticPopup_Hide('SOULBIND_CONDUIT_NO_CHANGES_CONFIRMATION')
        viewer.CommitConduitsButton:Click()
        assert(C_Soulbinds.GetInstalledConduitID(501)==0)
        viewer.Tree.nodeFrames[502]:Click('RightButton')
        assert(viewer.CommitConduitsButton:IsShown())
        viewer.CommitConduitsButton:Click()
        assert(C_Soulbinds.GetInstalledConduitID(502)==0)
    else
        assert(C_Soulbinds.GetInstalledConduitID(501)==61)
    end
    assert(not viewer:HandleEscape())
    assert(not viewer.CommitConduitsButton:IsShown())
    viewer.SelectGroup.buttonGroup:SelectAtIndex(2)
    assert(viewer.ActivateSoulbindButton:IsEnabled())
    viewer.SelectGroup.buttonGroup:SelectAtIndex(3)
    assert(not viewer.ActivateSoulbindButton:IsEnabled())
    for _, button in ipairs(viewer.SelectGroup.buttonGroup:GetButtons()) do
        local id=button:GetSoulbindID()
        if id==1 or id==2 then
            button:OnEnter()
            local specName=select(2,GetSpecializationInfoForSpecID(id==1 and 1486 or 1482))
            assert(specName and specName~='')
            local found=false
            for i=1,GameTooltip:NumLines() do
                local line=_G['GameTooltipTextLeft'..i]:GetText() or ''
                if line:find(specName,1,true) then found=true end
            end
            assert(found)
            button:OnLeave()
        end
    end
    viewer.SelectGroup.buttonGroup:SelectAtIndex(1)
    for _, count in ipairs({1,4}) do
        SupplySocketSnapshot(nil,false,'"canModify":true,"conduitCollectionCount":'..count,116)
        SetCVarBitfield('closedInfoFrames',LE_FRAME_TUTORIAL_SOULBIND_CONDUIT_LEARN,false)
        viewer:OnConduitCollectionUpdated()
        assert(GetCVarBitfield('closedInfoFrames',LE_FRAME_TUTORIAL_SOULBIND_CONDUIT_LEARN)==(count>=3))
    end
    viewer:Hide()
    assert(not viewer:IsShown())
end
