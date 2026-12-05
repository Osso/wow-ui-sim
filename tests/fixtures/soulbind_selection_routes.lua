-- Activation is selected through the original radio group and button script.
for _, index in ipairs({2,3}) do
    SupplySelectionSnapshot(true,3,1,true)
    local viewer = OpenSelectionViewer()
    viewer.SelectGroup.buttonGroup:SelectAtIndex(index)
    assert(viewer:GetOpenSoulbindID()==index and viewer.ActivateSoulbindButton:IsEnabled())
    viewer.ActivateSoulbindButton:Click()
    assert(viewer:IsActiveSoulbindOpen())
    assert(C_Soulbinds.GetActiveSoulbindID()==index)
    assert(not viewer.ActivateSoulbindButton:IsEnabled())
    viewer:Hide()
end
-- Learn the selectable branch, then attempt to switch from the learned node.
for _, allowed in ipairs({false,true}) do
    SupplySelectionSnapshot(allowed,2,2,true)
    local viewer = OpenSelectionViewer()
    local tree = viewer.Tree
    tree.nodeFrames[501]:Click('LeftButton')
    assert(tree.nodeFrames[501]:IsSelected() and tree.nodeFrames[502]:IsUnselected())
    tree.nodeFrames[502]:Click('LeftButton')
    assert(tree.nodeFrames[502]:IsSelected()==allowed)
    assert(tree.nodeFrames[501]:IsSelected()==not allowed)
    if allowed then
        tree.nodeFrames[501]:Click('LeftButton')
        assert(tree.nodeFrames[501]:IsSelected() and tree.nodeFrames[502]:IsUnselected())
    end
    viewer:Hide()
end
