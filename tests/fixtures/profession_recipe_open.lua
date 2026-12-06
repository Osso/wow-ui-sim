assert(C_AddOns.LoadAddOn('Blizzard_ProfessionsTemplates'))
local frame = CreateFrame('Frame')
frame:RegisterEvent('OPEN_RECIPE_RESPONSE')
local observed
frame:SetScript('OnEvent',function(_,_,id) observed=id end)
for _,case in ipairs({{'Item-A',2662},{'Item-B',2660}}) do
    A_Admin.SetOriginalCraftRecipe(case[1],case[2])
    observed=nil
    Professions.TransitionToRecraft(case[1])
    assert(observed == case[2])
end
