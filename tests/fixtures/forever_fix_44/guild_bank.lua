A_Admin.SetGuildInfo('Audit Charter', 'Officer', 10)
A_Admin.SetGuildBankMoney(250000)
A_Admin.SetMoney(100000)
A_Admin.SetGuildBankRankPermissions(2, limit, {7,7,7,7,7,7}, {10,10,10,10,10,10}, false)
A_Admin.AddGuildBankTab('General', 'Interface\\Icons\\INV_Misc_Bag_10', true, true, -1, -1, false)
A_Admin.OpenGuildBank()
tick()
local frame = GuildBankFrame
local button = frame.WithdrawButton
local function confirm(copper)
    assert(button:IsVisible() and button:IsEnabled())
    click(button)
    local dialog = assert(StaticPopup_FindVisible('GUILDBANK_WITHDRAW'))
    MoneyInputFrame_SetCopper(dialog.MoneyInputFrame, copper)
    local accept = dialog:GetButton1()
    assert(accept:IsVisible() and accept:IsEnabled())
    click(accept)
    assert(not dialog:IsVisible())
end

local function checkBalance(player, bank, available)
    assert(GetMoney() == player and GetGuildBankMoney() == bank,
        ('expected player/bank %d/%d, got %d/%d'):format(player, bank, GetMoney(), GetGuildBankMoney()))
    assert(GetGuildBankWithdrawMoney() == available, 'incorrect remaining allowance')
    assert(tonumber(GuildBankMoneyFrameGoldButton:GetText()) == bank / 10000, 'stale bank balance')
    if available >= 0 then
        assert(tonumber(GuildBankWithdrawMoneyFrameGoldButton:GetText()) == available / 10000,
            'stale allowance in original frame')
    end
end

assert(frame:IsVisible())
checkBalance(100000, 250000, limit)
if limit == 0 then
    assert(not button:IsEnabled())
    WithdrawGuildBankMoney(request)
    checkBalance(100000, 250000, 0)
elseif limit < 0 then
    assert(frame.MoneyFrameBG.UnlimitedLabel:IsVisible() and not frame.WithdrawMoneyFrame:IsVisible())
    confirm(request)
    confirm(request)
    checkBalance(100000 + 2 * request, 250000 - 2 * request, limit)
else
    local remaining = limit - request
    confirm(request)
    local shownAfterFirst = tonumber(GuildBankWithdrawMoneyFrameGoldButton:GetText())
    confirm(request)
    checkBalance(100000 + request, 250000 - request, remaining)
    assert(shownAfterFirst == remaining / 10000, 'first withdrawal did not refresh allowance')
    assert(GetGuildBankWithdrawGoldLimit() == limit / 10000, 'configured rank limit must not be spent')
    confirm(remaining)
    checkBalance(100000 + limit, 250000 - limit, 0)
    assert(not button:IsEnabled())
end
