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
-- The second recipe differs: each client has its own list.
local second = tContains(api.GetAllRecipeIDs(), 29545)
    and {29545, 'Fel Iron Plate Gloves', 23482, 'INVTYPE_HAND'}
    or {3319, 'Copper Chain Boots', 3469, 'INVTYPE_FEET'}
local samples = {{2662, 'Copper Chain Pants', 2852, 'INVTYPE_LEGS'}, second}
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
    checkRecipeRow(2660, 'Rough Sharpening Stone', true)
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
checkRecipeRow(2660, 'Rough Sharpening Stone', true)
openSlots(); menuRow(CHECK_ALL):Click(); tickProfession()
assert(not api.AreAnyInventorySlotsFiltered())
dropdown:CloseMenu(); tickProfession()
for _, sample in ipairs(samples) do checkRecipeRow(sample[1], sample[2], true) end
-- The original helper supplies the exclusive flag after clearing the filter.
Professions.SetInventorySlotFilter(labels[INVTYPE_LEGS]); tickProfession()
checkRecipeRow(2662, 'Copper Chain Pants', true)
checkRecipeRow(second[1], second[2], false)
Professions.SetInventorySlotFilter(labels[_G[second[4]]]); tickProfession()
checkRecipeRow(2662, 'Copper Chain Pants', false)
checkRecipeRow(second[1], second[2], true)
Professions.ClearSlotFilter(); tickProfession()
for _, sample in ipairs(samples) do checkRecipeRow(sample[1], sample[2], true) end
