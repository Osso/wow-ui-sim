local function checkDiet(slot, family, foods)
    selectPet(slot)
    local label = info.Type
    assert(label:IsVisible() and label:GetText() == family)
    label:GetScript('OnEnter')(label)
    assert(GameTooltip:IsShown() and GameTooltip:IsOwned(label))
    local line = _G['GameTooltipTextLeft' .. GameTooltip:NumLines()]
    assert(line:GetText() == PET_DIET_TEMPLATE:format(foods), line:GetText())
    label:GetScript('OnLeave')(label)
end
checkDiet(1, 'Cat', 'Meat' .. LIST_DELIMITER .. 'Fish')
checkDiet(2, 'Wolf', 'Meat')
