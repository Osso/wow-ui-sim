local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
for _, money in ipairs({10000000, 1000}) do
    A_Admin.SetMoney(money)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Registrar)
    A_Admin.AdvanceTime(.3)
    local b = GuildRegistrarButton1
    assert(b:IsVisible() and b:IsEnabled())
    b:Click()
    A_Admin.AdvanceTime(.3)
    assert(GuildRegistrarPurchaseFrame:IsVisible())
    assert(tonumber(GuildRegistrarMoneyFrameSilverButtonText:GetText()) == 10)
    assert(GetMoney() == money)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_HIDE', Enum.PlayerInteractionType.Registrar)
end
