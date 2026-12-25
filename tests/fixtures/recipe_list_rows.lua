-- The rows of a recipe in the original profession list, each scrolled into view.
-- The list realizes only the rows on screen. The first row is scrolled to last,
-- so it is the one that a caller can click.
function recipeListRows(name)
    local box = ProfessionsFrame.CraftingPage.RecipeList.ScrollBox
    local nodes, rows = {}, {}
    local provider = box:GetDataProvider()
    if not provider then return rows end
    for _, node in provider:EnumerateEntireRange() do
        local info = node:GetData().recipeInfo
        if info and info.name == name then table.insert(nodes, 1, node) end
    end
    for _, node in ipairs(nodes) do
        box:ScrollToElementData(node, ScrollBoxConstants.AlignCenter, 0, true)
        local row = box:FindFrame(node)
        if row and row:IsVisible() and row.Label:GetText() == name then
            table.insert(rows, 1, row)
        end
    end
    return rows
end
