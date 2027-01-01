local cases = {{node=501,conduit=61,item=6948,quality=2},{node=502,conduit=62,item=117,quality=4}}
local function collectionRow(viewer, case)
    local row = CreateFrame('Button',nil,viewer,'ConduitListConduitButtonTemplate')
    row:Init(C_Soulbinds.GetConduitCollectionDataByVirtualID(case.item))
    local r,g,b = row.ConduitName:GetTextColor()
    local expected=ColorManager.GetColorDataForItemQuality(case.quality)
    assert(math.abs(r-expected.r)<0.001 and math.abs(g-expected.g)<0.001 and math.abs(b-expected.b)<0.001)
    assert(row:MatchesID(case.conduit))
    return row
end
SupplySelectionSnapshot(true,3,3,true)
local viewer = OpenSelectionViewer()
local potency = C_Soulbinds.GetConduitCollection(Enum.SoulbindConduitType.Potency)
assert(#potency == 2 and potency[1].conduitID == 61 and potency[2].conduitItemID == 117)
assert(#C_Soulbinds.GetConduitCollection(Enum.SoulbindConduitType.Finesse) == 0)
assert(C_Soulbinds.GetConduitCollectionData(62).conduitRank == 2)
assert(C_Soulbinds.IsConduitInstalled(501) and not C_Soulbinds.IsConduitInstalled(999))
assert(viewer.ConduitList.ScrollBox:GetDataProvider():GetSize() == 1)
for _, case in ipairs(cases) do
    local row = collectionRow(viewer,case)
    local node=viewer.Tree.nodeFrames[case.node]
    assert(row.IconDark:IsShown() and not row.Pending:IsShown())
    assert(C_Soulbinds.FindNodeIDActuallyInstalled(1,case.conduit)==case.node)
    assert(C_Soulbinds.FindNodeIDActuallyInstalled(2,case.conduit)==0)
    node:Click('RightButton')
    row:Update()
    assert(not row.IconDark:IsShown() and not row.Pending:IsShown())
    assert(C_Soulbinds.FindNodeIDActuallyInstalled(1,case.conduit)==case.node)
    row:Click('RightButton')
    row:Update()
    assert(row.IconDark:IsShown() and not row.Pending:IsShown())
    row:Hide()
end
viewer:Hide()
SupplySelectionSnapshot(true,3,3,false)
viewer = OpenSelectionViewer()
for _, case in ipairs(cases) do
    local row = collectionRow(viewer,case)
    assert(not row.IconDark:IsShown())
    viewer.Tree:TryInstallConduitInSlot(case.node,case.conduit)
    row:Update()
    assert(row.Pending:IsShown() and row.IconDark:IsShown())
    -- A repeated request must return at the pending-ID check before restaging.
    local count=0
    local observer=CreateFrame('Frame')
    observer:RegisterEvent('SOULBIND_PENDING_CONDUIT_CHANGED')
    observer:SetScript('OnEvent',function() count=count+1 end)
    viewer.Tree:TryInstallConduitInSlot(case.node,case.conduit)
    assert(count==0 and row.Pending:IsShown())
    observer:UnregisterAllEvents()
    row:Click('RightButton')
    row:Update()
    assert(not row.Pending:IsShown() and not row.IconDark:IsShown())
    row:Hide()
end
viewer:Hide()
-- Matching virtual item preserves the previous cursor animation; a different item reevaluates it.
SupplySelectionSnapshot(true,3,3,true)
viewer=OpenSelectionViewer()
local tree=viewer.Tree
for i, case in ipairs(cases) do
    Soulbinds.SetPreviewConduit(Enum.SoulbindConduitType.Potency,case.conduit)
    tree:StopNodeAnimations()
    local node=tree.nodeFrames[case.node]
    A_Admin.FireEvent('CURSOR_CHANGED',true,Enum.UICursorType.Default,Enum.UICursorType.ConduitCollectionItem,case.item)
    assert(not node.PickupArrowsStatic:IsShown())
    A_Admin.FireEvent('CURSOR_CHANGED',true,Enum.UICursorType.Default,Enum.UICursorType.ConduitCollectionItem,cases[3-i].item)
    assert(node.PickupArrowsStatic:IsShown())
end
Soulbinds.ClearPreviewConduit()
viewer:Hide()
