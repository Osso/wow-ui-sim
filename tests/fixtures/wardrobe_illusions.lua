ToggleCollectionsJournal(5)
CollectionsJournal_SetTab(CollectionsJournal, 5)
local items = WardrobeCollectionFrame.ItemsCollectionFrame
items:SetActiveSlot(TransmogUtil.GetTransmogLocation('MAINHANDSLOT', Enum.TransmogType.Illusion, false))
-- The client table has 93 illusions; 32 of them are not listed before the character has them.
assert(#items.visualsList == 61, 'listed ' .. #items.visualsList)
assert(#items.filteredVisualsList == 60, 'the row that hides the enchant has no model')
local _, total = WardrobeCollectionFrame.progressBar:GetMinMaxValues()
assert(total == 61, 'total ' .. total)
assert(WardrobeCollectionFrame.progressBar:GetValue() == 7, 'collected ' .. WardrobeCollectionFrame.progressBar:GetValue())
local first = items.filteredVisualsList[1]
assert(first.sourceID == 5862 and first.isCollected, 'first ' .. first.sourceID)
items.Models[1]:GetScript('OnEnter')(items.Models[1])
assert(GameTooltipTextLeft1:GetText() == 'Titanguard', GameTooltipTextLeft1:GetText())

local C = C_TransmogCollection
local name, link, source = C.GetIllusionStrings(2673)
assert(name == 'Mongoose' and source == 'Boss Drop: Moroes in Karazhan')
assert(LinkUtil.ExtractLink(link) == 'transmogillusion', link)
-- A row that is not listed still has its texts.
assert(C.GetIllusionInfo(5924).isCollected == false)
assert(C.IsSpellItemEnchantmentHiddenVisual(5360) and not C.IsSpellItemEnchantmentHiddenVisual(2673))
