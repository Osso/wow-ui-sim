assert(C_AddOns.LoadAddOn('Blizzard_Professions'))
A_Admin.ClearBags()
A_Admin.AddBagItem(0,1,117,1)
A_Admin.AddBagItem(0,2,159,1)
local a = ItemLocation:CreateFromBagAndSlot(0,1)
local b = ItemLocation:CreateFromBagAndSlot(0,2)
local ga,gb = C_Item.GetItemGUID(a),C_Item.GetItemGUID(b)
A_Admin.SetOriginalCraftRecipe(ga,2662)
A_Admin.SetOriginalCraftRecipe(gb,2660)
A_Admin.LearnRecipe(2662)
A_Admin.LearnRecipe(2660)
A_Admin.SetRecraftEligibleItems(2662,{ga})
A_Admin.SetRecraftEligibleItems(2660,{gb})
ProfessionsFrame:Show()
ProfessionsFrame.CraftingPage:Show()
local form = ProfessionsFrame.CraftingPage.SchematicForm
local match = ItemButtonUtil.ItemContextMatchResult
for _,case in ipairs({{2662,a,b},{2660,b,a}}) do
    form.currentRecipeInfo = {recipeID=case[1],isRecraft=true}
    assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.ItemRecrafting)
    assert(ItemButtonUtil.GetItemContextMatchResultForItem(case[2]) == match.Match)
    assert(ItemButtonUtil.GetItemContextMatchResultForItem(case[3]) == match.Mismatch)
end
