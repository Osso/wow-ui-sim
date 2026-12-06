function tickProfession()
    for i = 1, 5 do A_Admin.AdvanceTime(.3) end
end
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
tickProfession()
professionPage = ProfessionsFrame.CraftingPage
recipeList = professionPage.RecipeList
assert(professionPage:IsVisible() and recipeList:IsVisible())
function recipeRows(name)
    local rows = {}
    for _, row in recipeList.ScrollBox:EnumerateFrames() do
        if row:IsVisible() and row.Label and row.Label:GetText() == name then
            table.insert(rows, row)
        end
    end
    return rows
end
function checkRecipeRow(id, name, expected)
    local found = tContains(C_TradeSkillUI.GetFilteredRecipeIDs(), id)
    assert(found == expected, name .. ' filtered ID mismatch')
    assert((#recipeRows(name) > 0) == expected, name .. ' visible row mismatch')
end
function searchRecipe(name)
    recipeList.SearchBox:SetFocus()
    recipeList.SearchBox:SetText(name)
    tickProfession()
end
