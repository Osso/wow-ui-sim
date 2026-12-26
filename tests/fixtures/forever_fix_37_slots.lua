local api = C_TradeSkillUI
local form = professionPage.SchematicForm
local dropdown = recipeList.FilterDropdown
local function menuRow(label)
    local frame = EnumerateFrames()
    while frame do
        if frame:IsVisible() and frame.fontString and frame.fontString:GetText() == label
            and frame:IsObjectType('Button') and frame:IsEnabled() then return frame end
        frame = EnumerateFrames(frame)
    end
    error('visible slot menu row missing: ' .. label)
end
local function openSlots()
    if dropdown:IsMenuOpen() then dropdown:CloseMenu() end
    dropdown:OpenMenu(); tickProfession()
    local row = menuRow(TRADESKILL_FILTER_SLOTS)
    A_Admin.SetMouseOverFrame(row)
    local down = row:GetScript('OnMouseDown')
    if down then down(row, 'LeftButton') end
    local enter = row:GetScript('OnEnter')
    if enter then enter(row) end
    tickProfession()
end
-- Each client has its own list. `plain` has no slot.
local samples = hasWarWithinLine and {
    {450224, 'Everforged Helm', 222433, 'INVTYPE_HEAD'},
    {450228, 'Everforged Gauntlets', 222437, 'INVTYPE_HAND'},
} or {
    {2662, 'Copper Chain Pants', 2852, 'INVTYPE_LEGS'},
    {3319, 'Copper Chain Boots', 3469, 'INVTYPE_FEET'},
}
local plain = hasWarWithinLine and {450216, 'Core Alloy'} or {2660, 'Rough Sharpening Stone'}
showSampleLine()
for _, sample in ipairs(samples) do
    local id, name, itemID, equipType = unpack(sample)
    searchRecipe(name)
    local ids = api.GetFilteredRecipeIDs()
    assert(#ids == 1 and ids[1] == id)
    assert(recipeListRows(name)[1]):Click(); tickProfession()
    assert(form:GetRecipeInfo().recipeID == id)
    local output = api.GetRecipeOutputItemData(id, {})
    assert(output.itemID == itemID and select(9, C_Item.GetItemInfo(itemID)) == equipType)
    local icon = form.OutputIcon
    assert(icon:IsVisible())
    GameTooltip:Hide(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(icon)
    assert(icon:GetScript('OnEnter'))(icon, true); tickProfession()
    assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == name)
    local foundSlot = false
    for i = 1, GameTooltip:NumLines() do
        local line = GameTooltip:GetLeftLine(i)
        if line and line:GetText() == _G[equipType] then foundSlot = true end
    end
    assert(foundSlot, name .. ' output tooltip slot missing')
    GameTooltip:Hide(); searchRecipe('')
end
openSlots()
local labels = {}
for i = 1, api.GetAllFilterableInventorySlotsCount() do
    local label = api.GetFilterableInventorySlotName(i)
    assert(label and label ~= '', 'slot row ' .. i .. ' has no name')
    labels[label] = i
end
for _, sample in ipairs(samples) do
    local name, label = sample[2], _G[sample[4]]
    local index = assert(labels[label], name .. ' slot is not filterable')
    local row = menuRow(label)
    assert(row:GetElementDescription():IsSelected())
    row:Click(); tickProfession()
    assert(api.IsInventorySlotFiltered(index))
    dropdown:CloseMenu(); tickProfession()
    for _, other in ipairs(samples) do checkRecipeRow(other[1], other[2], other[2] ~= name) end
    checkRecipeRow(plain[1], plain[2], true)
    openSlots()
    row = menuRow(label)
    assert(not row:GetElementDescription():IsSelected())
    row:Click(); tickProfession()
    assert(not api.IsInventorySlotFiltered(index))
    dropdown:CloseMenu(); tickProfession()
    for _, other in ipairs(samples) do checkRecipeRow(other[1], other[2], true) end
    openSlots()
end
menuRow(UNCHECK_ALL):Click(); tickProfession()
assert(api.AreAnyInventorySlotsFiltered())
dropdown:CloseMenu(); tickProfession()
for _, sample in ipairs(samples) do checkRecipeRow(sample[1], sample[2], false) end
checkRecipeRow(plain[1], plain[2], true)
openSlots(); menuRow(CHECK_ALL):Click(); tickProfession()
assert(not api.AreAnyInventorySlotsFiltered())
dropdown:CloseMenu(); tickProfession()
for _, sample in ipairs(samples) do checkRecipeRow(sample[1], sample[2], true) end
-- The original helper supplies the exclusive flag after clearing the filter.
local first, second = samples[1], samples[2]
Professions.SetInventorySlotFilter(labels[_G[first[4]]]); tickProfession()
checkRecipeRow(first[1], first[2], true)
checkRecipeRow(second[1], second[2], false)
Professions.SetInventorySlotFilter(labels[_G[second[4]]]); tickProfession()
checkRecipeRow(first[1], first[2], false)
checkRecipeRow(second[1], second[2], true)
Professions.ClearSlotFilter(); tickProfession()
for _, sample in ipairs(samples) do checkRecipeRow(sample[1], sample[2], true) end
