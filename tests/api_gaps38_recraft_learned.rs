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

#[test]
fn original_operation_info_distinguishes_contexts() {
    with_templates(OPERATION_INFO);
}

const OPERATION_INFO: &str = r#"
    local function crafting(id, skill)
        return {recipeID=id, baseDifficulty=150, bonusDifficulty=8, baseSkill=skill,
            bonusSkill=9,isQualityCraft=true,quality=2,craftingQuality=2,craftingQualityID=202,
            craftingDataID=123,lowerSkillThreshold=45,upperSkillTreshold=110,
            guaranteedCraftingQualityID=201,concentrationCurrencyID=300,concentrationCost=14,
            ingenuityRefund=7,bonusStats={{bonusStatName='Resourcefulness',bonusStatValue=skill,
                ratingDescription='rating',ratingPct=1.25,bonusRatingPct=2.5}}}
    end
    local function form(id, item, order)
        local schematic = {recipeID=id, hasCraftingOperationInfo=true, reagentSlotSchematics={
            {dataSlotIndex=1,dataSlotType=Enum.TradeskillSlotDataType.ModifiedReagent}}}
        local t = CreateProfessionsRecipeTransaction(schematic)
        t:SetRecraftAllocation(item)
        t:SetRecraftAllocationOrderID(order)
        return CreateFromMixins(ProfessionsRecipeSchematicFormMixin, {
            currentRecipeInfo={recipeID=id}, recipeSchematic=schematic, transaction=t})
    end
    local operation = form(100001, 'Item-0-1-117')
    A_Admin.SetCraftingOperationInfo(100001, {}, 'Item-0-1-117', false, crafting(100001, 51))
    A_Admin.SetCraftingOperationInfo(100001, {}, 'Item-0-2-159', true, crafting(100001, 79))
    operation.transaction:SetApplyConcentration(true)
    local result = operation:GetRecipeOperationInfo()
    assert(result.baseSkill == 51 and not operation.transaction:IsApplyingConcentration())
    assert(result.bonusStats[1].bonusStatValue == 51 and result.concentrationCost == 14)
    result.baseSkill=0; result.bonusStats[1].bonusStatValue=0
    assert(operation:GetRecipeOperationInfo().baseSkill == 51)
    operation.transaction:SetRecraftAllocation('Item-0-2-159')
    operation.transaction:SetApplyConcentration(true)
    assert(operation:GetRecipeOperationInfo().baseSkill == 79 and operation.transaction:IsApplyingConcentration())
    local t = operation.transaction
    t:GetAllocations(1):Allocate({itemID=210934},2)
    assert(operation:GetRecipeOperationInfo() == nil)
    A_Admin.SetCraftingOperationInfo(100001, t:CreateCraftingReagentInfoTbl(), 'Item-0-2-159', true, crafting(100001,88))
    assert(operation:GetRecipeOperationInfo().baseSkill == 88)
    t:GetAllocations(1):Allocate({itemID=210934},3)
    assert(operation:GetRecipeOperationInfo() == nil)
    operation.transaction:SetRecraftAllocation('Item-0-3-6948')
    assert(operation:GetRecipeOperationInfo() == nil)
    local first, second = form(100001,nil,'21'), form(100001,nil,'22')
    A_Admin.SetCraftingOrderOperationInfo(100001,{},'21',false,crafting(100001,82))
    A_Admin.SetCraftingOrderOperationInfo(100001,{},'22',false,crafting(100001,98))
    assert(first:GetRecipeOperationInfo().baseSkill == 82 and second:GetRecipeOperationInfo().baseSkill == 98)
    A_Admin.SetCraftingOrderOperationInfo(100001,{},'21',false,nil)
    assert(first:GetRecipeOperationInfo() == nil and second:GetRecipeOperationInfo().baseSkill == 98)
    for _, row in ipairs({{7001,21},{7002,84}}) do
        A_Admin.SetGatheringOperationInfo(row[1], {spellID=row[1],maxDifficulty=125,baseSkill=row[2],bonusSkill=5,bonusStats={}})
        local gathering = form(row[1])
        gathering.recipeSchematic.recipeType = Enum.TradeskillRecipeType.Gathering
        local result = gathering:GetRecipeOperationInfo()
        assert(result.spellID == row[1] and result.baseSkill == row[2] and #result.bonusStats == 0)
    end
"#;

#[test]
fn original_crafting_transactions_submit_distinct_targets() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_ProfessionsTemplates"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_ProfessionsTemplates")
            );
            env.exec(CRAFT_TRANSACTIONS).unwrap();
            assert_crafting_requests(env);
        },
    );
}

const CRAFT_TRANSACTIONS: &str = r#"
    A_Admin.ClearBags()
    for i, row in ipairs({{100001,117,2},{100002,159,3}}) do
        local recipe,id,count = unpack(row)
        local t = CreateProfessionsRecipeTransaction({recipeID=recipe,reagentSlotSchematics={}})
        A_Admin.AddBagItem(0,i,id,count)
        A_Admin.LearnRecipe(recipe)
        local item = Item:CreateFromBagAndSlot(0,i)
        local guid = item:GetItemGUID()
        A_Admin.SetEnchantEligibleItems(recipe,{}, {guid})
        A_Admin.SetRecipeSalvageItems(recipe, {id})
        A_Admin.SetOriginalCraftRecipe(guid,recipe)
        A_Admin.SetRecraftEligibleItems(recipe,{guid})
        t:SetEnchantAllocation(item)
        t:CraftEnchant(recipe,count)
        t:SetSalvageAllocation(item)
        t:CraftSalvage(count)
        t:SetRecraftAllocation(guid)
        assert(t:RecraftRecipe())
        A_Admin.SetRecraftEligibleItems(recipe,{})
        assert(not t:RecraftRecipe())
        t:CraftSalvage(count+1)
        A_Admin.SetEnchantEligibleItems(recipe,{}, {})
        t:CraftEnchant(recipe,count)
    end
"#;

fn assert_crafting_requests(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let state = env.state().borrow();
    let requests = &state.crafting.submissions.pending_crafts;
    let expected = [(100001, "Item-0-1-117", 2), (100002, "Item-0-2-159", 3)]
        .into_iter()
        .flat_map(|(recipe, item, casts)| expected_targets(recipe, item, casts))
        .collect::<Vec<_>>();
    let submitted = requests
        .iter()
        .map(|request| request.target.clone())
        .collect::<Vec<_>>();
    assert_eq!(submitted, expected);
    assert!(
        requests
            .iter()
            .all(|request| request.allocations.as_ref().is_some_and(Vec::is_empty))
    );
}

fn expected_targets(recipe: i32, item: &str, casts: i32) -> [wow_ui_sim::c_api::CraftTarget; 3] {
    use wow_ui_sim::c_api::CraftTarget;
    [
        CraftTarget::Enchant {
            recipe,
            casts,
            item: Some(item.into()),
        },
        CraftTarget::Salvage {
            recipe,
            casts,
            item: item.into(),
        },
        CraftTarget::Recraft { item: item.into() },
    ]
}

#[cfg(feature = "client-retail")]
fn with_professions(code: &str, observe: impl FnOnce(&wow_ui_sim::lua_api::WowLuaEnv)) {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &[
            "Blizzard_Professions",
            "Blizzard_StaticPopup_Game",
            "Blizzard_FrameXMLUtil",
        ],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_Professions"));
            env.state().borrow_mut().bank_reagent_object = Some(false);
            env.exec(code).unwrap();
            observe(env);
        },
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn original_profession_respec_dialog_checks_and_submits() {
    with_professions(RESPEC_DIALOG, assert_respec_decisions);
}

#[cfg(feature = "client-retail")]
const RESPEC_DIALOG: &str = r#"
    for _, row in ipairs({{8101,"Blacksmithing"},{8202,"Mining"}}) do
        local id,name = unpack(row)
        A_Admin.SetProfessionRespecContext(id,true)
        local dialog = StaticPopup_Show('CONFIRM_PROFESSION_RESPEC',name)
        assert(dialog and dialog:IsShown())
        StaticPopup_OnUpdate(dialog,0)
        assert(dialog:IsShown())
        StaticPopup_OnClick(dialog,1)
        assert(not dialog:IsShown())
        A_Admin.SetProfessionRespecContext(id,false)
        dialog = StaticPopup_Show('CONFIRM_PROFESSION_RESPEC',name)
        StaticPopup_OnUpdate(dialog,0)
        assert(not dialog:IsShown())
        A_Admin.SetProfessionRespecContext(id,true)
        dialog = StaticPopup_Show('CONFIRM_PROFESSION_RESPEC',name)
        StaticPopup_OnClick(dialog,2)
        assert(not dialog:IsShown())
    end
"#;

fn assert_respec_decisions(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    use wow_ui_sim::c_api::RespecDecision::{Cancel, Confirm};
    let state = env.state().borrow();
    let decisions = &state.crafting.submissions.pending_respec;
    assert_eq!(
        decisions,
        &[Confirm(8101), Cancel(8101), Confirm(8202), Cancel(8202)]
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn original_recraft_order_submits_matching_order_targets() {
    with_professions(RECRAFT_ORDER, assert_order_requests);
}

#[cfg(feature = "client-retail")]
const RECRAFT_ORDER: &str = r#"
    for _, entry in ipairs({{'21','Item-order-21'},{'22','Item-order-22'}}) do
        local order,item = unpack(entry)
        A_Admin.SetRecraftOrderTarget(order,item)
        local t = CreateProfessionsRecipeTransaction({recipeID=100001,reagentSlotSchematics={}})
        local view = CreateFromMixins(ProfessionsCrafterOrderViewMixin,{
            isOverrideCastBarActive=true,order={orderID=order,outputItemGUID=item},
            OrderDetails={SchematicForm={transaction=t}}})
        view:RecraftOrder()
        view.order.outputItemGUID = 'Item-wrong'
        view:RecraftOrder()
    end
"#;

fn assert_order_requests(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    use wow_ui_sim::c_api::CraftTarget;
    let state = env.state().borrow();
    let requests = &state.crafting.submissions.pending_crafts;
    assert_eq!(requests.len(), 2);
    for (index, (order, item)) in [("21", "Item-order-21"), ("22", "Item-order-22")]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            requests[index].target,
            CraftTarget::RecraftOrder {
                order: order.into(),
                item: item.into()
            }
        );
        assert!(requests[index].removed_modifications.is_none());
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_recraft_item_context_distinguishes_recipes() {
    with_professions(RECRAFT_CONTEXT, |_| {});
}

#[cfg(feature = "client-retail")]
const RECRAFT_CONTEXT: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0,1,117,1)
    A_Admin.AddBagItem(0,2,159,1)
    local a,b = ItemLocation:CreateFromBagAndSlot(0,1),ItemLocation:CreateFromBagAndSlot(0,2)
    local ga,gb = C_Item.GetItemGUID(a),C_Item.GetItemGUID(b)
    A_Admin.SetOriginalCraftRecipe(ga,100001); A_Admin.LearnRecipe(100001)
    A_Admin.SetOriginalCraftRecipe(gb,100002); A_Admin.LearnRecipe(100002)
    A_Admin.SetRecraftEligibleItems(100001,{ga})
    A_Admin.SetRecraftEligibleItems(100002,{gb})
    assert(C_TradeSkillUI.OpenTradeSkill(164))
    local form = ProfessionsFrame.CraftingPage.SchematicForm
    assert(ProfessionsFrame.CraftingPage:IsVisible())
    local match = ItemButtonUtil.ItemContextMatchResult
    for _, row in ipairs({{100001,a,b},{100002,b,a}}) do
        form.currentRecipeInfo = {recipeID=row[1],isRecraft=true}
        assert(ItemButtonUtil.GetItemContextMatchResultForItem(row[2]) == match.Match)
        assert(ItemButtonUtil.GetItemContextMatchResultForItem(row[3]) == match.Mismatch)
    end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_recraft_orders_and_profession_respec() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _,id in ipairs({8101,8202}) do
            A_Admin.SetProfessionRespecContext(id,true)
            assert(C_TradeSkillUI.CheckRespecNPC())
            C_TradeSkillUI.ConfirmProfessionRespec()
            assert(not C_TradeSkillUI.CheckRespecNPC())
            A_Admin.SetProfessionRespecContext(id,false)
            assert(not C_TradeSkillUI.CheckRespecNPC())
            C_TradeSkillUI.CancelProfessionRespec()
        end
        for _,row in ipairs({{'21','Item-order-21'},{'22','Item-order-22'}}) do
            A_Admin.SetRecraftOrderTarget(row[1],row[2])
            assert(C_TradeSkillUI.RecraftRecipeForOrder(row[1],row[2],{},nil,false))
            assert(not C_TradeSkillUI.RecraftRecipeForOrder(row[1],'Item-wrong',{},nil,false))
        end
    "#,
    )
    .unwrap();
    assert_respec_decisions(&env);
    assert_order_requests(&env);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_recraft_item_location_acceptance() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.AddBagItem(0,1,117,1); A_Admin.AddBagItem(0,2,159,1)
        local a,b = ItemLocation:CreateFromBagAndSlot(0,1),ItemLocation:CreateFromBagAndSlot(0,2)
        A_Admin.SetRecraftEligibleItems(100001,{C_Item.GetItemGUID(a)})
        A_Admin.SetRecraftEligibleItems(100002,{C_Item.GetItemGUID(b)})
        assert(C_TradeSkillUI.DoesRecraftingRecipeAcceptItem(a,100001))
        assert(not C_TradeSkillUI.DoesRecraftingRecipeAcceptItem(b,100001))
        assert(C_TradeSkillUI.DoesRecraftingRecipeAcceptItem(b,100002))
        assert(not C_TradeSkillUI.DoesRecraftingRecipeAcceptItem(a,100002))
    "#,
    )
    .unwrap();
}
