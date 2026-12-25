local item, slot = 1728, 16
A_Admin.ClearBags()
A_Admin.EquipItem(slot, item)
A_Admin.SetEquippedItemDurability(slot, wear, 100)
A_Admin.AddBagItem(0, 2, item, 1)
A_Admin.SetBagItemDurability(0, 2, wear, 100)
A_Admin.SetMoney(wallet)
A_Admin.OpenMerchant(true)
tick()
ToggleCharacter('PaperDollFrame')
tick()

local repair = MerchantRepairItemButton
assert(repair:IsVisible() and repair:IsEnabled())
repair:Click()
tick()
assert(InRepairMode() and not GetCursorInfo())

local equipment = CharacterMainHandSlot
assert(equipment:IsVisible() and equipment:IsEnabled())
A_Admin.SetMouseOverFrame(equipment)
equipment:GetScript('OnEnter')(equipment)
tick()
local data = GameTooltip:GetTooltipData()
assert(GameTooltip:IsVisible() and data and data.id == item)
assert(data.repairCost == (price ~= 0 and price or nil), 'unexpected equipped hover quote')
assert(GetInventoryItemID('player', slot) == item and GetInventoryItemDurability(slot) == wear)

local shownErrors = {}
hooksecurefunc(UIErrorsFrame, 'AddMessage', function(_, text) shownErrors[#shownErrors+1] = text end)
equipment:Click('LeftButton')
tick()
assert(GetInventoryItemID('player', slot) == item and not GetCursorInfo(), 'repair click lifted the equipped item')
local paid = price > 0 and wallet >= price
assert(GetInventoryItemDurability(slot) == (paid and 100 or wear), 'wrong equipped durability after repair click')
assert(GetMoney() == (paid and wallet - price or wallet), 'wrong wallet after repair click')
assert(InRepairMode(), 'repair cursor mode was lost')
assert(C_Container.GetContainerItemDurability(0, 2) == wear, 'repair changed the backpack copy')

assert(#shownErrors == 1, 'unaffordable repair did not display a game error')
assert(shownErrors[1] == ERR_NOT_ENOUGH_MONEY, 'repair displayed the wrong game error')
