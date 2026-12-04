A_Admin.SetManualClock(100)
A_Admin.SetCovenantRenown(1,1,{{level=1,locked=false,isMilestone=false,isCapstone=false}},false,false)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Soulbind)
assert(SoulbindViewer:IsVisible())
for _,fixture in ipairs({{501,61,502,62},{502,62,501,0}}) do
    local id,conduit,other,otherConduit=unpack(fixture)
    local node=SoulbindViewer.Tree.nodeFrames[id]; assert(node:IsVisible())
    node:Click('RightButton')
    local b=SoulbindViewer.CommitConduitsButton
    assert(b:IsVisible() and b:IsEnabled() and node.Pending:IsShown())
    assert(C_Soulbinds.GetInstalledConduitID(id)==conduit)
    b:Click()
    assert(C_Soulbinds.GetInstalledConduitID(id)==0)
    assert(C_Soulbinds.GetInstalledConduitID(other)==otherConduit)
    assert(not node.Pending:IsShown() and not b:IsShown())
end
