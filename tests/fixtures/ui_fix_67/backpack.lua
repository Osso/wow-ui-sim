local function find_bag(slot)
 local b=EnumerateFrames()
 while b do
   if b:IsVisible() and b.GetItemLocation and b.GetBagID and b:GetBagID()==0 and b:GetID()==slot then return b end
   b=EnumerateFrames(b)
 end
 error('backpack slot not visible: '..slot)
end
local function open_bag()
 if not ((ContainerFrame1 and ContainerFrame1:IsVisible()) or (ContainerFrameCombinedBags and ContainerFrameCombinedBags:IsVisible())) then OpenBackpack(); tick() end
end
