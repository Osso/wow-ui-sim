A_Admin.ClearBags()
A_Admin.SetMoney(100000)
A_Admin.SetMerchantItems({2840, 159})
A_Admin.SetMerchantOfferCost(1, 75)
A_Admin.SetMerchantOfferCost(2, 110)
A_Admin.OpenMerchant(false)
tick()
if not ((ContainerFrame1 and ContainerFrame1:IsVisible()) or (ContainerFrameCombinedBags and ContainerFrameCombinedBags:IsVisible())) then
    OpenBackpack()
    tick()
end

local function emptyBagButton(slot)
    assert(not C_Container.GetContainerItemID(0, slot), 'expected empty bag slot '..slot)
    local button = EnumerateFrames()
    while button do
        if button:IsVisible() and button.GetBagID and button:GetBagID() == 0 and button:GetID() == slot then
            assert(button:IsEnabled())
            return button
        end
        button = EnumerateFrames(button)
    end
    error('missing bag slot '..slot)
end

local offer = _G['MerchantItem'..index..'ItemButton']
assert(offer:IsVisible() and offer:IsEnabled())

assert(C_MerchantFrame.IsMerchantItemRefundable(index))
local wallet = GetMoney()
offer:Click('LeftButton')
tick()
assert(not MerchantFrame.extendedCost and not MerchantFrame.highPrice and GetCursorInfo() == 'merchant')
assert(GetMoney() == wallet, 'arming the offer paid for it')
emptyBagButton(slot):Click('LeftButton')
tick()
assert(GetMoney() == wallet - price, 'selected-slot checkout did not pay the offer price')
assert(C_Container.GetContainerItemID(0, slot) == item, 'chosen slot did not get the selected offer')
assert(not GetCursorInfo(), 'selected-slot checkout left the offer armed')
emptyBagButton(1):Click('LeftButton')
tick()
assert(GetMoney() == wallet - price and not C_Container.GetContainerItemID(0, 1), 'another bag click bought without a new offer pickup')
