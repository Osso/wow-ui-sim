-- Supplied socket state is unchanged; INFERRED selectors from native
-- Blizzard_ItemSocketingUI.lua/xml exercise the original free-function consumer.
debug.getregistry().__wow_C_ItemSocketInfo_state.isOpen = true
debug.getregistry().__wow_C_ItemSocketInfo_state.numSockets = 2
debug.getregistry().__wow_C_ItemSocketInfo_state.itemInfo = {
    name = "Socketed Helm", icon = 901, itemID = 6948, link = "item:6948",
    quality = 4, isRefundable = false, isBoundTradeable = true,
}
debug.getregistry().__wow_C_ItemSocketInfo_state.socketTypes = { [1] = "Red", [2] = "Blue" }
debug.getregistry().__wow_C_ItemSocketInfo_state.existingSockets = {
    [1] = { name = "Ruby", icon = 111, itemID = 6948, gemMatchesSocket = true, link = "item:6948" },
}
debug.getregistry().__wow_C_ItemSocketInfo_state.newSockets = {
    [2] = { name = "Bound Sapphire", icon = 222, itemID = 6948, gemMatchesSocket = false,
        link = "item:6948", isBound = true },
}
debug.getregistry().__wow_C_ItemSocketInfo_state.hasBoundGemProposed = true
assert(LoadAddOn("Blizzard_ItemSocketingUI"))
ItemSocketingFrame_OnEvent(ItemSocketingFrame, "SOCKET_INFO_UPDATE")
assert(ItemSocketingFrame:IsShown())
assert(ItemSocketingSocket1:IsShown() and ItemSocketingSocket2:IsShown())
assert(not ItemSocketingSocket3:IsShown())
-- Wrath GetTexture returns a string; these icon IDs have no listfile path.
assert(ItemSocketingSocket1IconTexture:GetTexture() == "111")
assert(ItemSocketingSocket2IconTexture:GetTexture() == "222")
assert(ItemSocketingSocket1Shine:IsShown())
assert(ItemSocketingFrame.itemIsBoundTradeable)
assert(ItemSocketingSocketButton:IsEnabled() == 1)
ItemSocketingSocket1:GetScript("OnEnter")(ItemSocketingSocket1)
assert(GameTooltip:IsShown() and GameTooltip:IsOwned(ItemSocketingSocket1))
assert(GameTooltip:NumLines() > 0)
