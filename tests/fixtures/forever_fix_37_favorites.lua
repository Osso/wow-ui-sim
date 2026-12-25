local api = C_TradeSkillUI
local form = professionPage.SchematicForm
local events = {}
local observer = CreateFrame('Frame')
observer:RegisterEvent('TRADE_SKILL_FAVORITES_CHANGED')
observer:RegisterEvent('TRADE_SKILL_LIST_UPDATE')
observer:SetScript('OnEvent', function(_, event, favorite, id)
    table.insert(events, {event, favorite, id})
end)
local function checkFavorite(id, name, expected)
    assert(form.FavoriteButton:GetChecked() == expected)
    assert(api.IsRecipeFavorite(id) == expected and api.GetRecipeInfo(id).favorite == expected)
    assert(#recipeListRows(name) == (expected and 2 or 1), name .. ' Favorites row count')
    recipeList.ScrollBox:ScrollToBegin(true)
    local header = false
    for _, row in recipeList.ScrollBox:EnumerateFrames() do
        local text = row.Label or row.Text -- Retail category Label; Forever ListHeader Text.
        if row:IsVisible() and text and text:IsVisible() and text:GetText() == PROFESSIONS_CATEGORY_FAVORITE then header = true end
    end
    assert(header == expected, 'Favorites heading visibility')
end
local function checkEvents(id, favorite)
    local changed, refreshed = false, false
    for _, event in ipairs(events) do
        if event[1] == 'TRADE_SKILL_FAVORITES_CHANGED' and event[2] == favorite and event[3] == id then changed = true end
        if event[1] == 'TRADE_SKILL_LIST_UPDATE' then refreshed = true end
    end
    assert(changed and refreshed, 'favorite change must refresh the list')
end
-- The second recipe differs: each client has its own list.
local second = tContains(api.GetAllRecipeIDs(), 29545) and {29545, 'Fel Iron Plate Gloves'}
    or {3319, 'Copper Chain Boots'}
for _, sample in ipairs({{2662, 'Copper Chain Pants'}, second}) do
    local id, name = unpack(sample)
    local row = assert(recipeListRows(name)[1], 'recipe missing: ' .. name)
    row:Click(); tickProfession()
    assert(form:GetRecipeInfo().recipeID == id and form.FavoriteButton:IsVisible())
    checkFavorite(id, name, false)
    events = {}
    form.FavoriteButton:Click(); tickProfession()
    checkFavorite(id, name, true)
    checkEvents(id, true)
    -- Original search control rebuilds the same list without changing favorite state.
    searchRecipe('zzzzNoRecipe'); assert(#api.GetFilteredRecipeIDs() == 0)
    searchRecipe('')
    assert(#recipeListRows(name) == 2 and api.IsRecipeFavorite(id))
    recipeListRows(name)[1]:Click(); tickProfession()
    events = {}
    form.FavoriteButton:Click(); tickProfession()
    checkFavorite(id, name, false)
    checkEvents(id, false)
end
