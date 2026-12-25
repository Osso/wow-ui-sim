local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
A_Admin.SetManualClock(100)
A_Admin.ClearBags()
if auditCount > 0 then A_Admin.AddBagItem(0, 5, auditItem, auditCount) end
if auditForever then
    OpenProfessionUIToSkillLine(164)
else
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
    -- The page opens with the newest expansion line. The profession lists the recipes of all lines.
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(164))
end
local function tick()
    for i = 1, 5 do A_Admin.AdvanceTime(.3) end
end
tick()
local page = ProfessionsFrame.CraftingPage
local list = page.RecipeList
assert(page:IsVisible() and list.FilterDropdown:IsVisible())
local function visible(name)
    return #recipeListRows(name) > 0
end
local function contains(id)
    for _, candidate in ipairs(C_TradeSkillUI.GetFilteredRecipeIDs()) do
        if candidate == id then return true end
    end
    return false
end
local function checkRecipe(id, name, expected)
    assert(contains(id) == expected, name .. ' filtered ID mismatch')
    assert(visible(name) == expected, name .. ' visible row mismatch')
end
local function menuRow()
    if list.FilterDropdown:IsMenuOpen() then list.FilterDropdown:CloseMenu() end
    list.FilterDropdown:OpenMenu(); tick()
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and f.fontString and f.fontString:GetText() == CRAFT_IS_MAKEABLE
            and f.GetElementDescription and f:IsObjectType('Button') and f:IsEnabled() then return f end
        f = EnumerateFrames(f)
    end
    error('Have Materials menu row not realized')
end
assert(C_TradeSkillUI.GetCraftableCount(2662) == auditPants)
assert(C_TradeSkillUI.GetCraftableCount(2660) == auditStone)
assert(not C_TradeSkillUI.GetOnlyShowMakeableRecipes())
checkRecipe(2662, 'Copper Chain Pants', true)
checkRecipe(2660, 'Rough Sharpening Stone', true)
local row = menuRow()
assert(not row:GetElementDescription():IsSelected())
row:Click(); tick()
assert(C_TradeSkillUI.GetOnlyShowMakeableRecipes())
assert(menuRow():GetElementDescription():IsSelected())
list.FilterDropdown:CloseMenu(); tick()
checkRecipe(2662, 'Copper Chain Pants', auditPants > 0)
checkRecipe(2660, 'Rough Sharpening Stone', auditStone > 0)
if auditPants > 0 then
    local box = list.SearchBox
    assert(box:IsVisible()); box:SetFocus(); box:SetText('Rough Sharpening Stone'); tick()
    assert(#C_TradeSkillUI.GetFilteredRecipeIDs() == 0, 'search excludes the makeable recipe')
    checkRecipe(2662, 'Copper Chain Pants', false)
    box:SetText('Copper Chain Pants'); tick()
    local ids = C_TradeSkillUI.GetFilteredRecipeIDs()
    assert(#ids == 1 and ids[1] == 2662, 'search control')
    checkRecipe(2662, 'Copper Chain Pants', true)
    checkRecipe(2660, 'Rough Sharpening Stone', false)
end
