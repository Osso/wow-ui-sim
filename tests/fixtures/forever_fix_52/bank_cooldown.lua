A_Admin.SetManualClock(100)
local function tick()
    for _ = 1, 8 do A_Admin.AdvanceTime(.05) end
end
A_Admin.SetBankViewableTypes({Enum.BankType.Character, bank})
A_Admin.SetPurchasedBankTabData(bank, {{ID=bag, name='Items', icon=134400, depositFlags=0,
    tabCleanupConfirmation='Clean', tabNameEditBoxHeader='Rename'}})
A_Admin.AddBagItem(bag, 1, item, 1)
A_Admin.AddBagItem(0, 5, item, 1)
A_Admin.SetItemCooldown(item, duration)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker); tick()
assert(BankFrame:IsVisible())
if bank == Enum.BankType.Account then
    for tab in BankFrame.bankPageTabPool:EnumerateActive() do
        if tab:IsVisible() and tab.bankType == bank and tab.pageNumber == 1 then
            assert(tab:GetScript('OnMouseUp'))(tab, 'LeftButton', true)
            break
        end
    end
end
tick()
assert(BankFrame:GetActiveBankType() == bank)
local button = assert(BankFrame.BankPanel:FindItemButtonByBankTabAndContainerSlotID(bag, 1))
assert(button:IsVisible() and button.itemInfo.itemID == item)
local function assertOverlay(expected)
    local start, seconds = C_Container.GetContainerItemCooldown(bag, 1)
    assert(seconds == expected)
    local actualStart, actualDuration = button.Cooldown:GetCooldownTimes()
    assert(button.Cooldown:IsVisible() and math.abs(actualStart - start * 1000) < 1 and actualDuration == expected * 1000,
        ('bank bag %d item %d overlay was %s/%s, expected %d ms'):format(bag, item, actualStart, actualDuration, expected * 1000))
end
assertOverlay(duration)
A_Admin.SetItemCooldown(item, duration + 3); tick()
assertOverlay(duration + 3)
A_Admin.SetItemCooldown(item, 0); tick()
assert(not button.Cooldown:IsVisible(), 'bank cooldown did not clear')
