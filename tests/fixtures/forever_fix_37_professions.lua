function tickProfession()
    for i = 1, 5 do A_Admin.AdvanceTime(.3) end
end
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
tickProfession()
professionPage = ProfessionsFrame.CraftingPage
recipeList = professionPage.RecipeList
assert(professionPage:IsVisible() and recipeList:IsVisible())
function checkRecipeRow(id, name, expected)
    local found = tContains(C_TradeSkillUI.GetFilteredRecipeIDs(), id)
    assert(found == expected, name .. ' filtered ID mismatch')
    assert((#recipeListRows(name) > 0) == expected, name .. ' visible row mismatch')
end
-- A page lists the recipes of one line. Both samples of a test are in one line: of The War Within
-- where the client has it, else the only Blacksmithing line.
hasWarWithinLine = tContains(C_TradeSkillUI.GetAllRecipeIDs(), 450224)
function showSampleLine()
    if not hasWarWithinLine then return end
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2872))
    tickProfession()
end
function searchRecipe(name)
    recipeList.SearchBox:SetFocus()
    recipeList.SearchBox:SetText(name)
    tickProfession()
end
