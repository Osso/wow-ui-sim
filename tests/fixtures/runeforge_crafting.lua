A_Admin.ClearBags()
A_Admin.AddBagItem(0, 1, 25, 1)
local base = { bagID = 0, slotIndex = 1 }
local empty = { bagID = 0, slotIndex = 9 }
local slotName = _G[select(9, C_Item.GetItemInfo(25))]
local power = '"%d":{"runeforgePowerID":%d,"state":%d,"name":"Power","descriptionSpellID":1,"description":"Text",'
    .. '"iconFileID":1,"matchesSpec":%s,"matchesCovenant":true,"slots":["%s"]}'
A_Admin.SetRuneforgeAvailability('{"components":{"25":{"powerID":501,"modifiers":[2840,2835]}},"powers":{'
    .. table.concat({
        power:format(501, 501, 0, 'true', slotName),
        power:format(502, 502, 1, 'false', slotName),
        power:format(503, 503, 2, 'true', 'Elsewhere'),
    }, ',') .. '}}')

local function ids(...)
    local primary, other = C_LegendaryCrafting.GetRuneforgePowers(...)
    return table.concat(primary, ',') .. '/' .. table.concat(other, ',')
end
assert(ids() == '501,503/502')
assert(ids(base) == '501/502')
assert(ids(nil, 1) == '501/502')
assert(ids(nil, 2) == '501/')
assert(ids(nil, 3) == '/502')

local components = C_LegendaryCrafting.GetRuneforgeLegendaryComponentInfo(base)
assert(components.powerID == 501 and table.concat(components.modifiers, ',') == '2840,2835')

local preview = C_LegendaryCrafting.GetRuneforgeItemPreviewInfo(base, 501, { 2840, 2835 })
assert(preview.itemGUID == C_Item.GetItemGUID(base))
assert(preview.itemName == C_Item.GetItemInfo(25))
assert(preview.itemLevel == C_Item.GetCurrentItemLevel(base))
assert(C_LegendaryCrafting.GetRuneforgeItemPreviewInfo(empty) == nil)

local name, lines = C_LegendaryCrafting.GetRuneforgeModifierInfo(base, 501, 2, { 2840, 2835 })
assert(name == C_Item.GetItemInfo(2835) and type(lines) == 'table')

local started = {}
local listener = CreateFrame('Frame')
listener:RegisterEvent('UNIT_SPELLCAST_SENT')
listener:SetScript('OnEvent', function(_, _, _, _, _, spellID) started[#started + 1] = spellID end)
local modifiers = { 2840, 2835 }
C_LegendaryCrafting.CraftRuneforgeLegendary(
    C_LegendaryCrafting.MakeRuneforgeCraftDescription(empty, 501, modifiers))
assert(#started == 0)
local description = C_LegendaryCrafting.MakeRuneforgeCraftDescription(base, 501, modifiers)
assert(description.baseItem.slotIndex == 1 and description.runeforgePowerID == 501)
assert(#description.modifiers == 2)
C_LegendaryCrafting.CraftRuneforgeLegendary(description)
-- Forever has no spell with this ID, so no cast starts there.
local craftSpell = C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID()
assert(started[1] == (C_Spell.GetSpellInfo(craftSpell) and craftSpell))
assert(select('#', C_LegendaryCrafting.UpgradeRuneforgeLegendary(base, base)) == 0)
