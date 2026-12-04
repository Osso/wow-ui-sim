local function checkDiet(slot, family, foods)
    selectPet(slot)
    local label = info.Type
    assert(label:IsVisible() and label:GetText():find(family, 1, true))
    label:GetScript('OnEnter')(label)
    assert(GameTooltip:IsShown() and GameTooltip:IsOwned(label))
    local line = assert(GameTooltip:GetLeftLine(GameTooltip:NumLines()))
    assert(line:GetText() == PET_DIET_TEMPLATE:format(foods), line:GetText())
    label:GetScript('OnLeave')(label)
end
checkDiet(1, 'Cat', 'Meat' .. LIST_DELIMITER .. 'Fish')
checkDiet(2, 'Wolf', 'Meat')
