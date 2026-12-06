assert(C_AddOns.LoadAddOn('Blizzard_Professions'))
local page = Mixin(CreateFrame('Frame'),ProfessionsCraftingOrderPageMixin)
local button = CreateFrame('Button',nil,page)
button.Icon = button:CreateTexture()
page.BrowseFrame = {FavoritesSearchButton=button}
C_TradeSkillUI.SetProfessionChildSkillLineID(164)
for _,id in ipairs({365729,365730}) do
    C_TradeSkillUI.SetRecipeFavorite(id,false)
    page:UpdateFavoritesButton()
    assert(not button:IsEnabled() and button.Icon:IsDesaturated())
    C_TradeSkillUI.SetRecipeFavorite(id,true)
    page:UpdateFavoritesButton()
    assert(button:IsEnabled() and not button.Icon:IsDesaturated())
    C_TradeSkillUI.SetRecipeFavorite(id,false)
end
local panel = Mixin({},ProfessionsMixin)
local changes = 0
-- The original Update method dispatches UpdateTabs; record that dispatch without
-- constructing the unrelated specialization and tab-system widgets.
function panel:UpdateTabs() changes = changes + 1 end
for _,profession in ipairs({Enum.Profession.Blacksmithing,Enum.Profession.Mining}) do
    panel.professionInfo = {profession=profession}
    panel.isCraftingOrdersTabEnabled = false
    local before = changes
    A_Admin.SetNearProfessionSpellFocus(profession,false)
    panel:Update()
    assert(changes == before)
    A_Admin.SetNearProfessionSpellFocus(profession,true)
    panel:Update()
    assert(changes == before+1)
end
-- Exercise original page lifecycle using actual frame widgets for the filter.
page.BrowseFrame.RecipeList = {SearchBox=CreateFrame('EditBox',nil,page),ScrollBox={}}
function page:GetProfessionFrame() return {} end
function page:CheckForClaimedOrder() end
function page:StoreCollapses() end
C_TradeSkillUI.SetShowLearned(true)
C_TradeSkillUI.SetShowUnlearned(true)
for _,id in ipairs({365729,365730}) do
    assert(tContains(C_TradeSkillUI.GetFilteredRecipeIDs(),2662))
    assert(tContains(C_TradeSkillUI.GetFilteredRecipeIDs(),id))
    page:OnShow()
    assert(not tContains(C_TradeSkillUI.GetFilteredRecipeIDs(),2662))
    assert(tContains(C_TradeSkillUI.GetFilteredRecipeIDs(),id))
    page:OnHide()
    assert(tContains(C_TradeSkillUI.GetFilteredRecipeIDs(),2662))
end
