//! Original profession recraft flyout eligibility.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn original_recraft_flyout_distinguishes_learned_items() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_ProfessionsTemplates"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ProfessionsTemplates")
            );
            env.exec(RECRAFT_ELIGIBILITY).unwrap();
        },
    );
}

const RECRAFT_ELIGIBILITY: &str = r#"
                local behavior = CreateProfessionsRecraftFlyout({})
                local first = {itemGUID='Item-0-00000001'}
                local second = {itemGUID='Item-0-00000002'}
                assert(not behavior:IsElementEnabled(first))
                A_Admin.SetOriginalCraftRecipe(first.itemGUID, 990001)
                A_Admin.SetOriginalCraftRecipe(second.itemGUID, 990002)
                A_Admin.LearnRecipe(990001)
                assert(behavior:IsElementEnabled(first) and not behavior:IsElementEnabled(second))
                A_Admin.UnlearnRecipe(990001)
                A_Admin.LearnRecipe(990002)
                assert(not behavior:IsElementEnabled(first) and behavior:IsElementEnabled(second))
                assert(not behavior:IsElementEnabled({itemGUID='Item-0-00000003'}))
            "#;

fn with_templates(code: &str) {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_ProfessionsTemplates"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ProfessionsTemplates")
            );
            env.exec(code).unwrap();
        },
    );
}

#[test]
fn original_target_flyouts_project_recipe_and_inventory() {
    with_templates(TARGET_FLYOUTS);
}

const TARGET_FLYOUTS: &str = r#"
    local function transaction(id)
        return CreateProfessionsRecipeTransaction({recipeID=id, reagentSlotSchematics={}, quantityMax=2})
    end
    local a,b = transaction(100001),transaction(100002)
    A_Admin.AddBagItem(0, 1, 117, 3)
    A_Admin.AddBagItem(0, 2, 159, 1)
    local guidA = C_Item.GetItemGUID(ItemLocation:CreateFromBagAndSlot(0,1))
    local guidB = C_Item.GetItemGUID(ItemLocation:CreateFromBagAndSlot(0,2))
    assert(guidA and guidB and guidA ~= guidB)
    A_Admin.SetRecraftEligibleItems(100001,{guidA})
    A_Admin.SetRecraftEligibleItems(100002,{guidB})
    assert(CreateProfessionsRecraftFlyout(a):GetElements(false).items[1]:GetItemGUID() == guidA)
    assert(CreateProfessionsRecraftFlyout(b):GetElements(false).items[1]:GetItemGUID() == guidB)
    local all = C_TradeSkillUI.GetRecraftItems()
    assert(#all == 2 and tContains(all,guidA) and tContains(all,guidB))
    A_Admin.SetEnchantEligibleItems(100001,{}, {guidB})
    A_Admin.SetEnchantEligibleItems(100002,{}, {guidA})
    assert(CreateProfessionsEnchantFlyout(a):GetElements(false).items[1]:GetItemGUID() == guidB)
    assert(CreateProfessionsEnchantFlyout(b):GetElements(false).items[1]:GetItemGUID() == guidA)
    A_Admin.SetRecipeHideUnownedFlags(100001,true,false)
    A_Admin.SetRecipeHideUnownedFlags(100002,false,true)
    local locked,show = CreateProfessionsRecraftFlyout(a):GetUnownedFlags()
    assert(locked and not show)
    locked,show = CreateProfessionsRecraftFlyout(b):GetUnownedFlags()
    assert(not locked and show)
    A_Admin.SetRecipeSalvageItems(100001,{117})
    A_Admin.SetRecipeSalvageItems(100002,{159})
    local flyA,flyB = CreateProfessionsSalvageFlyout(a),CreateProfessionsSalvageFlyout(b)
    local itemsA,itemsB = flyA:GetElements(false).items,flyB:GetElements(false).items
    assert(#itemsA == 1 and itemsA[1]:GetItemGUID() == guidA)
    assert(#itemsB == 1 and itemsB[1]:GetItemGUID() == guidB)
    -- A target row exists only while the item is in the corresponding carried stack.
    A_Admin.AddBagItem(0,1,6948,1)
    A_Admin.AddBagItem(0,2,6948,1)
    itemsA,itemsB = flyA:GetElements(false).items,flyB:GetElements(false).items
    assert(#itemsA == 1 and itemsA[1]:GetItemID() == 117 and not itemsA[1]:GetItemGUID())
    assert(#itemsB == 1 and itemsB[1]:GetItemID() == 159 and not itemsB[1]:GetItemGUID())
"#;

#[test]
fn original_reagent_slot_status_projects_distinct_recipe_locks() {
    with_templates(REAGENT_LOCKS);
}

const REAGENT_LOCKS: &str = r#"
    local schematic = {slotInfo={mcrSlotID=90,requiredSkillRank=0}}
    local a = {recipeID=100001,skillLineAbilityID=50001,categoryID=1}
    local b = {recipeID=100002,skillLineAbilityID=50002,categoryID=1}
    A_Admin.SetCraftingReagentSlotStatus(90,100001,50001,true,'Needs tool')
    A_Admin.SetCraftingReagentSlotStatus(90,100002,50002,true,'Needs rank')
    local locked,reason = Professions.GetReagentSlotStatus(schematic,a)
    assert(locked and reason == 'Needs tool')
    locked,reason = Professions.GetReagentSlotStatus(schematic,b)
    assert(locked and reason == 'Needs rank')
    A_Admin.SetCraftingReagentSlotStatus(90,100002,50002,false,'')
    locked,reason = Professions.GetReagentSlotStatus(schematic,b)
    assert(not locked and reason == '')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_recraft_transition_uses_item_recipe_identity() {
    with_templates(RECRAFT_TRANSITION);
}

#[cfg(feature = "client-retail")]
const RECRAFT_TRANSITION: &str = r#"
    local first,second = 'Item-0-1-117','Item-0-2-159'
    A_Admin.SetOriginalCraftRecipe(first,100001,50001)
    A_Admin.SetOriginalCraftRecipe(second,100002,50002)
    local observed
    hooksecurefunc(C_TradeSkillUI,'OpenRecipe',function(id) observed=id end)
    Professions.TransitionToRecraft(first)
    assert(observed == 100001 and Professions.GetRecraftingTransitionData().itemGUID == first)
    local id,ability = C_TradeSkillUI.GetOriginalCraftRecipeID(first)
    assert(id == 100001 and ability == 50001)
    Professions.TransitionToRecraft(second)
    assert(observed == 100002 and Professions.GetRecraftingTransitionData().itemGUID == second)
    id,ability = C_TradeSkillUI.GetOriginalCraftRecipeID(second)
    assert(id == 100002 and ability == 50002)
"#;

#[test]
fn original_reagent_tooltip_projects_text_and_recraft_validity() {
    with_templates(REAGENT_TOOLTIP);
}

const REAGENT_TOOLTIP: &str = r#"
    local function transaction(id)
        return CreateProfessionsRecipeTransaction({recipeID=id,reagentSlotSchematics={}})
    end
    local function containsLine(expected)
        for i=1,GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft'..i]
            if line and line:GetText() == expected then return true end
        end
        return false
    end
    local a,b = transaction(100001),transaction(100002)
    local rA,rB = Professions.CreateItemReagent(117),Professions.CreateItemReagent(159)
    local aa,bb = Professions.CreateCraftingReagentInfoBonusTbl(rA),Professions.CreateCraftingReagentInfoBonusTbl(rB)
    local guidA,guidB = 'Item-0-1-117','Item-0-2-159'
    a:SetRecraftAllocation(guidA)
    b:SetRecraftAllocation(guidB)
    A_Admin.SetCraftingReagentDifficulty(1,aa,'Difficulty Alpha')
    A_Admin.SetCraftingReagentDifficulty(1,bb,'Difficulty Beta')
    A_Admin.SetCraftingReagentBonus(100001,1,aa,guidA,{'Bonus Alpha'})
    A_Admin.SetCraftingReagentBonus(100002,1,bb,guidB,{'Bonus Beta'})
    A_Admin.SetRecraftReagentValidity(guidA,rA,true)
    A_Admin.SetRecraftReagentValidity(guidB,rB,false)
    GameTooltip:SetOwner(UIParent,'ANCHOR_NONE')
    GameTooltip:ClearLines()
    Professions.AddTooltipInfo(rA,GameTooltip,a)
    assert(containsLine('Difficulty Alpha') and containsLine('Bonus Alpha'))
    assert(not containsLine('Difficulty Beta') and not containsLine(PROFESSIONS_DISALLOW_DOWNGRADE))
    GameTooltip:ClearLines()
    Professions.AddTooltipInfo(rB,GameTooltip,b)
    assert(containsLine('Difficulty Beta') and containsLine('Bonus Beta'))
    assert(not containsLine('Bonus Alpha') and containsLine(PROFESSIONS_DISALLOW_DOWNGRADE))
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_recipe_identity_returns_supplied_ability() {
    with_templates(
        r#"
        A_Admin.SetOriginalCraftRecipe('Item-A',100001,50001)
        A_Admin.SetOriginalCraftRecipe('Item-B',100002,50002)
        local a, x = C_TradeSkillUI.GetOriginalCraftRecipeID('Item-A')
        local b, y = C_TradeSkillUI.GetOriginalCraftRecipeID('Item-B')
        assert(a == 100001 and x == 50001 and b == 100002 and y == 50002)
    "#,
    );
}
