local function tick() A_Admin.AdvanceTime(.4) end
-- `auditForever` is a local of the Forever test. Its two items have a supplied socket.
local cases = auditForever and {{11,2933,'CharacterFinger0Slot','Seal of Wrynn'},
                                {2,18404,'CharacterNeckSlot','Onyxia Tooth Pendant'}}
    or {{11,249920,'CharacterFinger0Slot','Eye of Midnight'},
        {2,250247,'CharacterNeckSlot','Amulet of the Abyssal Hymn'}}
local plainNeck = auditForever and 17111 or 268291
for _,case in ipairs(cases) do
    local slot,id,button,name=unpack(case)
    A_Admin.EquipItem(slot,id); tick()
    if not CharacterFrame:IsVisible() then ToggleCharacter('PaperDollFrame'); tick() end
    local b=assert(_G[button]); assert(b:IsVisible() and b:IsEnabled())
    assert(GetInventoryItemID('player',slot)==id and C_Item.GetItemNumSockets(id)==1)
    SetModifiedClick('EXPANDITEM','SHIFT'); A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('EXPANDITEM')); b:Click('RightButton')
    A_Admin.SetShiftKeyDown(false); tick()
    assert(ItemSocketingFrame and ItemSocketingFrame:IsVisible(),'socket panel did not open for '..name)
    assert(C_ItemSocketInfo.GetSocketItemInfo()==name)
    assert(ItemSocketingDescriptionTextLeft1:IsVisible() and ItemSocketingDescriptionTextLeft1:GetText()==name)
    assert(C_ItemSocketInfo.GetNumSockets()==1 and C_ItemSocketInfo.GetSocketTypes(1)=='Prismatic')
    local sockets=ItemSocketingFrame.SocketingContainer.SocketFrames
    assert(sockets[1]:IsVisible() and not sockets[2]:IsVisible())
    HideUIPanel(ItemSocketingFrame); tick()
end
A_Admin.EquipItem(2,plainNeck); tick()
if not CharacterFrame:IsVisible() then ToggleCharacter('PaperDollFrame'); tick() end
assert(CharacterNeckSlot:IsVisible() and C_Item.GetItemNumSockets(plainNeck)==0)
A_Admin.SetShiftKeyDown(true); CharacterNeckSlot:Click('RightButton')
A_Admin.SetShiftKeyDown(false); tick()
assert(not ItemSocketingFrame:IsVisible(), 'non-socketed item opened a socket panel')
