A_Admin.ClearBags()
A_Admin.SetMoney(1000)
A_Admin.SetMerchantItems({2840, 159})
A_Admin.SetMerchantOfferCost(offerIndex, price)
A_Admin.AddBagItem(0, source, owned, 1)
A_Admin.OpenMerchant(false)
tick()
open_bag()
local bagButton = find_bag(source)
local offer = _G['MerchantItem'..offerIndex..'ItemButton']
assert(bagButton:IsEnabled() and offer:IsVisible() and offer:IsEnabled())
local sourceLink = C_Container.GetContainerItemLink(0, source)
assert(sourceLink and C_Container.GetContainerItemID(0, source) == owned)
bagButton:Click('LeftButton')
assert(CursorHasItem() and select(2, GetCursorInfo()) == owned)
offer:Click('RightButton')
tick()
assert(not GetCursorInfo(), 'generic checkout did not clear the owned-item cursor')
assert(C_Container.GetContainerItemID(0, source) == owned and C_Container.GetContainerItemLink(0, source) == sourceLink,
    'generic checkout lost the owned item from its source')
assert(C_Item.GetItemCount(owned) == 1 and C_Item.GetItemCount(purchased) == 1 and GetMoney() == 1000 - price,
    'generic checkout did not conserve the owned item and settle once')
-- The consumer can request a stale offer after the offer list changes.
bagButton:Click('LeftButton')
assert(CursorHasItem() and select(2, GetCursorInfo()) == owned)
BuyMerchantItem(GetMerchantNumItems() + 1)
assert(not GetCursorInfo() and C_Container.GetContainerItemID(0, source) == owned and GetMoney() == 1000 - price,
    'offer-lookup miss did not restore the owned item before checkout')
