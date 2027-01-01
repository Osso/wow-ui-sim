//! InitiateRolePoll and BeginTrade driven through their original popups
//! after full game startup.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_game_ui() -> WowLuaEnv {
    let ui = common::blizzard_ui_dir();
    let env = common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

const ROLE_POLL_CASES: &str = r#"
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1, "Thrynn", 2, 80)
A_Admin.SetPartyMember(2, "Kazzara", 1, 80)
A_Admin.SetPlayerClass(8) -- a mage only deals damage
A_Admin.SetPremadeGroupFinderStyle(Enum.PremadeGroupFinderStyle.Mainline)
assert(not AreClassRolesSoftSuggestions())
A_Admin.SetPartyLeader(1)
assert(InitiateRolePoll() == false and not RolePollPopup:IsShown(), "not the leader")
A_Admin.SetPartyLeader(0)
assert(InitiateRolePoll() == true and RolePollPopup:IsShown(), "ROLE_POLL_BEGIN opens the poll")
assert(not RolePollPopupRoleButtonTank:IsEnabled() and RolePollPopupRoleButtonDPS:IsEnabled(), "strict availability")
StaticPopupSpecial_Hide(RolePollPopup)
A_Admin.SetPlayerClass(5) -- a priest also heals
A_Admin.SetPremadeGroupFinderStyle(Enum.PremadeGroupFinderStyle.Vanilla)
assert(AreClassRolesSoftSuggestions())
assert(InitiateRolePoll() and RolePollPopup:IsShown())
assert(RolePollPopupRoleButtonHealer:IsEnabled())
-- Forever consumes this flag in RolePoll.lua; Retail does not consult it.
if expectRetail then
    assert(not RolePollPopupRoleButtonTank:IsEnabled())
else
    assert(RolePollPopupRoleButtonTank:IsEnabled() and not RolePollPopupRoleButtonTank.isRecommended)
end
StaticPopupSpecial_Hide(RolePollPopup)
A_Admin.SetPartySize(0)
assert(InitiateRolePoll() == false, "solo players cannot poll")

"#;

#[test]
fn role_poll_opens_original_popup_for_group_leader() {
    test_timeout! {
        let env = load_game_ui();
        let lua = format!("local expectRetail = {}\n{}", cfg!(feature = "client-retail"), ROLE_POLL_CASES);
        env.exec(&lua).expect("role poll consumer");
    }
}

/// Clean room 403: only value 2 of game rule 93 makes the class roles suggestions.
#[cfg(feature = "client-wowforever")]
#[test]
fn class_roles_are_suggestions_only_with_value_two_of_rule_93() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            assert(AreClassRolesSoftSuggestions() == true, 'the start value of Forever is 2')
            for value, soft in pairs({[0] = false, [1] = false, [2] = true, [3] = false}) do
                A_Admin.SetGameRule('PremadeGroupFinderStyle', value)
                assert(AreClassRolesSoftSuggestions() == soft, 'value ' .. value)
            end
            A_Admin.SetGameRule('PremadeGroupFinderStyle', nil)
            assert(AreClassRolesSoftSuggestions() == false)
            "#,
        )
        .unwrap();
}

const TRADE_CASES: &str = r#"
assert(not pcall(A_Admin.RequestTrade, ""), "requester name")
A_Admin.RequestTrade("Thrall")
local dialog = StaticPopup_FindVisible("TRADE")
assert(dialog and dialog:GetTextFontString():GetText():find("Thrall", 1, true), "TRADE popup")
dialog.ButtonContainer.Button1:Click()
assert(TradeFrame:IsShown(), "BeginTrade opens the trade window")
HideUIPanel(TradeFrame)
A_Admin.RequestTrade("Jaina")
StaticPopup_FindVisible("TRADE").ButtonContainer.Button2:Click()
assert(not TradeFrame:IsShown(), "declined")
BeginTrade()
assert(not TradeFrame:IsShown(), "a declined request cannot be begun")
"#;

#[test]
fn trade_request_drives_original_popup() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(TRADE_CASES).expect("trade request consumer");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn trade_request_resolves_the_original_recipient_label() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            for _, partner in ipairs({"Thrall", "Jaina"}) do
                A_Admin.RequestTrade(partner)
                StaticPopup_FindVisible("TRADE").ButtonContainer.Button1:Click()
                assert(TradeFrameRecipientNameText:GetText() == partner,
                    TradeFrameRecipientNameText:GetText())
                HideUIPanel(TradeFrame)
            end
        "#).expect("trade partner label");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn trade_panel_updates_empty_and_occupied_slots() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            InitiateTrade("Jaina")
            A_Admin.FireEvent("TRADE_SHOW")
            TradeFrame_Update(TradeFrame)
            assert(not TradeHighlightPlayer:IsShown())
            assert(not TradeHighlightRecipient:IsShown())
            assert(not TradePlayerItem1Name:GetText() or TradePlayerItem1Name:GetText() == "")
        "#).expect("empty trade state");
        let mut sim = env.state().borrow_mut();
        let trade = sim.active_trade.as_mut().unwrap();
        trade.player_slots[0] = 212405;
        trade.target_slots[1] = 273784;
        drop(sim);
        env.exec(r#"
            TradeFrame_Update(TradeFrame)
            assert(TradePlayerItem1ItemButton.Alert.itemKey.id == 212405)
            assert(TradeRecipientItem2ItemButton.Alert.itemKey.id == 273784)
        "#).expect("occupied trade state");
        env.exec("AcceptTrade()").unwrap();
        env.process_timers().expect("deliver the accept update");
        env.exec("assert(TradeHighlightPlayer:IsShown() and not TradeHighlightRecipient:IsShown())").unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn profession_specialization_stages_supplied_config_for_apply_button() {
    use wow_ui_sim::c_api::profession_spec_inputs::ProfessionPathRanks;
    test_timeout! {
        let env = load_game_ui();
        env.state().borrow_mut().profession_spec_inputs.path_ranks_by_config.insert(
            (90101, 8101), ProfessionPathRanks { current: 1, effective_max: 4 });
        env.exec(r#"
            A_Admin.SetProfessionSpecSkillLines({{skillLineID=2907,configID=8101,specTabIDs={9101},currency={numAvailable=12,currencyName='Marks'}}})
            A_Admin.SetProfessionSpecTabInfo(9101,{rootNodeID=90101,name='Test specialization',description='Test',rootIconID=134414,highlights={}})
            ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click()
            ProfessionsFrame:GetTabButton(ProfessionsFrame.specializationsTabID):Click('LeftButton')
            local page=ProfessionsFrame.SpecPage
            page:UpdateConfigButtonsState()
            assert(not page.ApplyButton:IsEnabled())
        "#).unwrap();
        env.state().borrow_mut().profession_spec_inputs.path_ranks_by_config.insert(
            (90101, 8101), ProfessionPathRanks { current: 2, effective_max: 4 });
        env.exec(r#"
            local page=ProfessionsFrame.SpecPage
            page:UpdateConfigButtonsState()
            assert(page.ApplyButton:IsEnabled(), 'supplied changed rank enables Apply')
        "#).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn customer_orders_search_filters_original_recipe_rows() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            ShowProfessionsCustomerOrdersFrame()
            local page = ProfessionsCustomerOrdersFrame.BrowseOrders
            assert(page.SearchBar.SearchButton:IsEnabled(), 'customer options parsed')
            assert(page.CategoryList.ScrollBox:GetDataProvider():GetSize(false) > 2)
            for _, entry in ipairs({{'Blacksmith', 1229598}, {'Leatherworker', 1229599}}) do
                page.SearchBar.SearchBox:SetText(entry[1])
                page.SearchBar.SearchButton:Click()
                local provider = page.RecipeList.ScrollBox:GetDataProvider()
                assert(provider:GetSize() == 1, 'search: '..entry[1])
                assert(provider:Find(1).option.spellID == entry[2], 'recipe: '..entry[1])
            end
        "#).expect("original customer order search");
    }
}

#[cfg(feature = "client-retail")]
fn customer_order_details(
    customer_name: &str,
) -> wow_ui_sim::c_api::crafting_reagents::CraftingOrderDetails {
    wow_ui_sim::c_api::crafting_reagents::CraftingOrderDetails {
        order_state: 2,
        expiration_time: 2000000000.0,
        claim_end_time: 0.0,
        min_quality: 1,
        consortium_cut: 0.0,
        is_fulfillable: true,
        reagent_state: 1,
        customer_guid: None,
        customer_name: Some(customer_name.into()),
        crafter_guid: None,
        crafter_name: None,
        npc_customer_creature_id: None,
        output_item_hyperlink: None,
        output_item_guid: None,
        recraft_item_hyperlink: None,
        npc_order_rewards: vec![],
        npc_crafting_order_set_id: 0,
        npc_treasure_id: 0,
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn customer_orders_original_list_refreshes_after_cancellation() {
    test_timeout! {
        let env = load_game_ui();
        env.state().borrow_mut().crafting.reagents.placement_results.extend([
            customer_order_details("First customer"), customer_order_details("Second customer")]);
        env.exec(r#"
            ShowProfessionsCustomerOrdersFrame()
            for _, ability in ipairs({52333, 52334}) do
                C_CraftingOrders.PlaceNewOrder({skillLineAbilityID=ability, orderType=0, orderDuration=0, tipAmount=10,
                    customerNotes='', reagentInfos={{reagent={itemID=238528},quantity=1},{reagent={itemID=237366},quantity=2},
                    {reagent={itemID=238204},quantity=5}}, craftingReagentItems={}})
            end
            local frame=ProfessionsCustomerOrdersFrame
            frame.OrdersTab:Click()
            local function status(id)
                local provider=frame.MyOrdersPage.OrderList.ScrollBox:GetDataProvider()
                assert(provider:GetSize()==2, 'two local orders in original list')
                for i=1,2 do local row=provider:Find(i).option; if row.orderID==id then return row.orderState end end
            end
            assert(status('1')==Enum.CraftingOrderState.Created and status('2')==Enum.CraftingOrderState.Created, 'both created')
            C_CraftingOrders.CancelOrder('1')
            assert(status('1')==Enum.CraftingOrderState.Canceled and status('2')==Enum.CraftingOrderState.Created, 'only first canceled')
        "#).expect("original customer orders cancellation refresh");
    }
}

#[cfg(feature = "client-retail")]
const ORDER_CONSUMER_CASES: &str = r#"
ShowProfessionsCustomerOrdersFrame()
local frame = ProfessionsCustomerOrdersFrame
local form = frame.Form
local function place(ability, recipe, tip)
    form.order = {skillLineAbilityID=ability, orderType=Enum.CraftingOrderType.Public, isRecraft=false}
    form.committed = false
    form.depositCost = 0
    form.duration = Enum.CraftingOrderDuration.Short
    form.pendingOrderPlacement = true
    local schematic = C_TradeSkillUI.GetRecipeSchematic(recipe, false)
    form.transaction = CreateAndInitFromMixin(ProfessionsRecipeTransactionMixin, schematic)
    for slot, info in ipairs(schematic.reagentSlotSchematics) do
        if info.required then
            form.transaction:OverwriteAllocation(slot, info.reagents[1], info.quantityRequired)
        end
    end
    form.PaymentContainer.TipMoneyInputFrame:SetAmount(tip)
    form.pendingOrderPlacement = false
    form:ListOrder()
    assert(form.pendingOrderPlacement and not form.PaymentContainer.ListOrderButton:IsEnabled())
end
place(52333, recipeA, 1200)
place(52334, recipeB, 2500)
frame.OrdersTab:Click()
local list = frame.MyOrdersPage.OrderList.ScrollBox:GetDataProvider()
assert(list:GetSize()==2)
local rows = {}
for i=1,2 do local order=list:Find(i).option; rows[order.orderID]=order end
assert(rows['1'].tipAmount == 1200 and rows['2'].tipAmount == 2500)
-- Original form requests the current public listings and computes suggested commission.
for _, entry in ipairs({{52333,1300},{52334,2600}}) do
    form.order.skillLineAbilityID = entry[1]
    form.PaymentContainer.TipMoneyInputFrame:SetAmount(0)
    form:RequestCurrentListingsForCommission()
    assert(form.PaymentContainer.TipMoneyInputFrame:GetAmount() == entry[2])
end
-- Cancel via the original payment button's installed handler.
form.order = rows['1']; form.PaymentContainer.CancelOrderButton:GetScript('OnClick')()
local status = {}
list = frame.MyOrdersPage.OrderList.ScrollBox:GetDataProvider()
for i=1,2 do local order=list:Find(i).option; status[order.orderID]=order.orderState end
assert(status['1']==Enum.CraftingOrderState.Canceled and status['2']==Enum.CraftingOrderState.Created)
-- Two supplied external orders with different tips and ability IDs.
place(52333, recipeA, 4100)
place(52334, recipeB, 5200)
A_Admin.SetCraftingOrderCrafterProfession('3', 1)
A_Admin.SetCraftingOrderCrafterProfession('4', 1)
assert(C_AddOns.LoadAddOn('Blizzard_Professions'))
A_Admin.SetSelectedProfession(164)
local page = ProfessionsFrame.OrdersPage
page.professionInfo = C_TradeSkillUI.GetChildProfessionInfo()
page.orderType = Enum.CraftingOrderType.Public
page:RequestOrders(nil, false, false)
local function externalRows()
    local provider=page.BrowseFrame.OrderList.ScrollBox:GetDataProvider()
    local result = {}
    for i=1,provider:GetSize() do local row=provider:Find(i).option; result[row.orderID]=row end
    return result
end
local external = externalRows()
assert(external['3'].tipAmount==4100 and external['4'].tipAmount==5200 and not external['2'])
local view=page.OrderView
local function click(button, row)
    view.order=row
    button:GetScript('OnClick')()
end
for _,id in ipairs({'3','4'}) do
    click(view.OrderInfo.StartOrderButton, external[id])
    assert(C_CraftingOrders.GetClaimedOrder().orderID==id)
    click(view.OrderInfo.ReleaseOrderButton, external[id])
    assert(C_CraftingOrders.GetClaimedOrder()==nil)
end
view.DeclineOrderDialog.NoteEditBox.ScrollingEditBox:SetText('decline first')
click(view.DeclineOrderDialog.ConfirmButton, external['3'])
page:RequestOrders(nil,false,false)
assert(not externalRows()['3'] and externalRows()['4'])
click(view.OrderInfo.StartOrderButton, external['4'])
view.OrderDetails.FulfillmentForm.NoteEditBox.ScrollingEditBox:SetText('complete second')
click(view.CompleteOrderButton, external['4'])
assert(C_CraftingOrders.GetClaimedOrder()==nil)
page:RequestOrders(nil,false,false)
assert(not next(externalRows()))
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_crafting_order_customer_and_crafter_lifecycle() {
    test_timeout! {
        let env = load_game_ui();
        let (recipe_a, recipe_b) = {
            let mut sim = env.state().borrow_mut();
            let inputs = &mut sim.crafting.reagents;
            inputs.placement_results.extend(["One", "Two", "Three", "Four"].map(customer_order_details));
            (inputs.order_recipes[&52333], inputs.order_recipes[&52334])
        };
        let lua = format!("local recipeA, recipeB = {recipe_a}, {recipe_b}\n{ORDER_CONSUMER_CASES}");
        env.exec(&lua).expect("original crafting order customer and crafter lifecycle");
        let sim = env.state().borrow();
        let inputs = &sim.crafting.reagents;
        assert_eq!(inputs.orders[&3].details.order_state, 6);
        assert_eq!(inputs.orders[&4].details.order_state, 11);
        assert_eq!(inputs.crafter_notes[&3], "decline first");
        assert_eq!(inputs.crafter_notes[&4], "complete second");
    }
}

/// Retail has no ranged slot: main-hand bows, guns, crossbows and wands are
/// ranged. PaperDollFrame_SetAttackPower picks its label from IsRangedWeapon.
#[cfg(feature = "client-retail")]
const WEAPON_CASES: &str = r#"
local statFrame = CharacterStatsPane.statsFramePool:Acquire()
local function attackPowerTag()
    PAPERDOLL_STATINFO.ATTACK_AP.updateFunc(statFrame, "player")
    return statFrame.tooltip
end
local function hasTag(tag) return attackPowerTag():find(tag, 1, true) ~= nil end
A_Admin.UnequipItem(16)
A_Admin.UnequipItem(17)
assert(hasTag(MELEE_ATTACK_POWER) and not IsDualWielding(), "unarmed")
A_Admin.EquipItem(16, 273784) -- Ancestral Amani Recurve (bow)
assert(hasTag(RANGED_ATTACK_POWER), attackPowerTag())
assert(not IsDualWielding(), "a bow alone")
A_Admin.EquipItem(16, 212405) -- one-hand sword
assert(hasTag(MELEE_ATTACK_POWER), attackPowerTag())
A_Admin.EquipItem(17, 212405)
assert(IsDualWielding(), "two one-hand weapons")
A_Admin.UnequipItem(17)
assert(not IsDualWielding(), "empty off hand")
CharacterStatsPane.statsFramePool:Release(statFrame)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn equipped_weapon_queries_drive_paper_doll_attack_power_label() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(WEAPON_CASES).expect("equipped weapon queries");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn mail_attachment_click_swaps_owned_items() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            A_Admin.SetManualClock(100); A_Admin.ClearBags(); A_Admin.ClearInbox()
            A_Admin.AddBagItem(0,5,2840,8); A_Admin.AddBagItem(0,6,1728,1)
            A_Admin.OpenMailbox(); MailFrameTab2:Click()
            local b = SendMailAttachment1
            assert(b:IsVisible() and b:IsEnabled())
            C_Container.PickupContainerItem(0,5); b:Click('LeftButton')
            assert(select(2,GetSendMailItem(1)) == 2840 and not CursorHasItem())
            local copperIcon = b:GetNormalTexture():GetTexture()
            C_Container.PickupContainerItem(0,6); b:Click('LeftButton')
            assert(select(2,GetSendMailItem(1)) == 1728 and select(2,GetCursorInfo()) == 2840, "displaced bars must remain on cursor")
            assert(b:GetNormalTexture():GetTexture() ~= copperIcon)
            b:Click('LeftButton')
            assert(select(2,GetSendMailItem(1)) == 2840 and select(2,GetCursorInfo()) == 1728)
            assert(select(4,GetSendMailItem(1)) == 8 and b:GetNormalTexture():GetTexture() == copperIcon)
            SendMailAttachment2:Click('LeftButton')
            assert(select(2,GetSendMailItem(2)) == 1728 and not CursorHasItem())
        "#).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn quick_keybind_cancel_restores_last_committed_key() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
            local a=ActionButton1; local command=a.commandName
            local original=GetBindingKey(command); assert(original and a:IsVisible())
            local function edit(key)
                QuickKeybindFrame:Show(); a:GetScript('OnEnter')(a)
                assert(KeybindListener:IsListening())
                QuickKeybindFrame:OnKeyDown(key)
                assert(GetBindingKey(command)==key and GetBindingAction(key)==command)
            end
            edit('F7'); QuickKeybindFrame.CancelButton:Click()
            assert(not QuickKeybindFrame:IsVisible() and GetBindingKey(command)==original, "Cancel must restore the original key")
            assert(GetBindingAction('F7')~=command and a.HotKey:GetText()==original)
            edit('F8'); QuickKeybindFrame.OkayButton:Click()
            assert(not QuickKeybindFrame:IsVisible() and GetBindingKey(command)=='F8')
            edit('F9'); QuickKeybindFrame.CancelButton:Click()
            assert(GetBindingKey(command)=='F8' and a.HotKey:GetText()=='F8')
            assert(GetBindingAction('F9')~=command)

            QuickKeybindFrame:Show()
            local ownKeys = QuickKeybindFrame.UseCharacterBindingsButton
            assert(GetCurrentBindingSet() == Enum.BindingSet.Account and not ownKeys:GetChecked())
            ownKeys:Click()
            assert(GetCurrentBindingSet() == Enum.BindingSet.Character and ownKeys:GetChecked())
            edit('PAD1'); QuickKeybindFrame.OkayButton:Click()
            assert(math.abs(a.HotKey:GetWidth() - a:GetWidth()) < 0.01, "a game pad key has the full width")
            Settings.SelectAccountBindings()
            assert(GetCurrentBindingSet() == Enum.BindingSet.Account and GetBindingKey(command) == 'F8')
        "#).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn trade_player_item_click_withdraws_staged_bag_item() {
    test_timeout! {
        let env = load_game_ui();
        env.exec(r#"
            A_Admin.ClearBags(); A_Admin.RequestTrade('Jaina')
            StaticPopup_FindVisible('TRADE'):GetButton1():Click()
            for _, row in ipairs({{1,5,1728,1},{2,6,2840,8}}) do
                local slot,bagSlot,item,count=unpack(row)
                A_Admin.AddBagItem(0,bagSlot,item,count)
                local b=_G['TradePlayerItem'..slot..'ItemButton']
                local label=_G['TradePlayerItem'..slot..'Name']
                assert(b:IsVisible() and b:IsEnabled())
                C_Container.PickupContainerItem(0,bagSlot); b:Click()
                assert(GetTradePlayerItemLink(slot) and label:GetText() ~= '')
                assert(not CursorHasItem()); b:Click()
                assert(not GetTradePlayerItemLink(slot) and select(2,GetCursorInfo())==item, "withdrawal must empty row and return item")
                assert(not label:GetText() or label:GetText()=='')
                C_Container.PickupContainerItem(0,bagSlot)
                assert(C_Container.GetContainerItemID(0,bagSlot)==item)
                assert(C_Container.GetContainerItemInfo(0,bagSlot).stackCount==count)
                assert(TradeFrame:IsShown() and not CursorHasItem())
            end
        "#).unwrap();
    }
}

#[test]
fn original_island_queue_projects_supplied_scenario() {
    let env = load_game_ui();
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_IslandsQueueUI'))
        local f = IslandsQueueFrame
        local selector = f.DifficultySelectorFrame
        A_Admin.SetPartySize(2)
        for _, row in ipairs({{1,54321,54322},{2,65432,65433}}) do
            local maxSize = GetNumGroupMembers() + row[1] - 1
            local json = ('[{"difficultyId":%d,"previewRewardQuestId":%d},{"difficultyId":%d,"previewRewardQuestId":%d}]'):format(1,row[2],2,row[3])
            A_Admin.SetIslandsQueueScenario(maxSize,row[2],json,nil)
            selector:UpdateQueueText()
            assert(selector.QueueButton:GetText() == (row[1]==1 and ISLANDS_QUEUE_SET_SAIL or ISLANDS_QUEUE_FIND_CREW))
            f.WeeklyQuest:OnShow()
            assert(f.WeeklyQuest.questID == row[2] and f.WeeklyQuest.QuestReward.questID == row[2])
            selector:PreloadQuestRewardInformation()
            local requests = A_Admin.GetIslandRewardRequests()
            assert(#requests == 2 and requests[1] == row[2] and requests[2] == row[3])
            f.WeeklyQuest:OnHide()
        end
    "#).unwrap();
}

#[test]
fn original_island_queue_close_clears_only_its_interaction() {
    let env = load_game_ui();
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_IslandsQueueUI'))")
        .unwrap();
    let island: i32 = env
        .eval("return Enum.PlayerInteractionType.IslandQueue")
        .unwrap();
    let other: i32 = env
        .eval("return Enum.PlayerInteractionType.Banker")
        .unwrap();
    for other_active in [false, true] {
        let mut sim = env.state().borrow_mut();
        sim.active_player_interactions.insert(island);
        if other_active {
            sim.active_player_interactions.insert(other);
        }
        drop(sim);
        env.exec("IslandsQueueFrame:OnHide()").unwrap();
        let sim = env.state().borrow();
        assert!(!sim.active_player_interactions.contains(&island));
        assert_eq!(
            sim.active_player_interactions.contains(&other),
            other_active
        );
    }
}

#[cfg(feature = "client-retail")]
const RECRAFT_SOUND_SETUP: &str = r#"
    ShowProfessionsCustomerOrdersFrame()
    A_Admin.AddBagItem(0, 7, 117, 1)
    A_Admin.AddBagItem(0, 8, 159, 1)
    function SelectItemForSound(slot, recipe)
        local form = ProfessionsCustomerOrdersFrame.Form
        form.committed = false
        CloseProfessionsItemFlyout()
        local schematic = C_TradeSkillUI.GetRecipeSchematic(recipe, false)
        form.transaction = CreateAndInitFromMixin(ProfessionsRecipeTransactionMixin, schematic)
        form.order = {spellID=recipe, isRecraft=true, orderType=Enum.CraftingOrderType.Public}
        local guid = C_Item.GetItemGUID(ItemLocation:CreateFromBagAndSlot(0, slot))
        assert(guid)
        A_Admin.SetOriginalCraftRecipe(guid, recipe, 52333)
        A_Admin.SetRecraftEligibleItems(recipe, {guid})
        A_Admin.SetCraftingQualityRecord('recipe', recipe, 1, '{"quality":1}')
        A_Admin.SetCraftingQualityRecord('recipe', recipe, 2, '{"quality":2}')
        local input = form.RecraftSlot.InputSlot
        input:GetScript('OnMouseDown')(input, 'LeftButton', true)
        assert(IsProfessionsItemFlyoutOpen(), 'original recraft item flyout must open')
        for _, child in ipairs({form:GetChildren()}) do
            if child.GetBehavior and child:IsShown() then
                child:TriggerEvent(ProfessionsFlyoutMixin.Event.ItemSelected, child, {itemGUID=guid})
                CloseProfessionsItemFlyout()
                assert(form.recraftGUID == guid, "original form must apply selected item")
                return
            end
        end
        error('original flyout was not found')
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_recraft_flyout_requests_item_specific_drop_sounds() {
    let env = load_game_ui();
    env.exec(RECRAFT_SOUND_SETUP).unwrap();
    let kind: i32 = env.eval("return Enum.ItemSoundType.Drop").unwrap();
    let recipe = env.state().borrow().crafting.reagents.order_recipes[&52333];
    for (slot, item, kit) in [(7, 117, 861), (8, 159, 839)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.item_sound_kits
                .insert((item, u32::try_from(kind).unwrap()), kit);
            sim.bag_items.get_mut(&(0, slot)).unwrap().hyperlink = Some(format!("item:{item}"));
        }
        env.exec(&format!("SelectItemForSound({slot}, {recipe})"))
            .unwrap();
        assert_eq!(env.state().borrow().last_sound_kit_requested, Some(kit));
    }
}

#[test]
fn original_variables_loaded_gates_the_cooldown_broadcaster() {
    let ui = common::blizzard_ui_dir();
    let mut loaded = Vec::new();
    for restricted in [true, false] {
        let env = common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
        common::load_game_startup_inventory(&env);
        env.apply_post_load_workarounds();
        env.state().borrow_mut().outgoing_addon_chat_restricted = restricted;
        let is_loaded = "return (C_AddOns.IsAddOnLoaded('Blizzard_CooldownBroadcaster'))";
        assert!(
            !env.eval::<bool>(is_loaded).unwrap(),
            "must start load-on-demand"
        );
        env.fire_event("VARIABLES_LOADED").unwrap();
        loaded.push(env.eval::<bool>(is_loaded).unwrap());
    }
    assert_eq!(loaded, [false, true], "original broadcaster load decisions");
}

#[test]
fn original_world_map_submits_read_then_cancel_emote_requests() {
    use wow_ui_sim::lua_api::state::EmoteRequest;

    let env = load_game_ui();
    env.exec("WorldMapFrame:Hide()").unwrap();
    env.state().borrow_mut().emote_requests.clear();
    env.exec("WorldMapFrame:Show(); assert(WorldMapFrame:IsShown())")
        .unwrap();
    let shown = std::mem::take(&mut env.state().borrow_mut().emote_requests);
    env.exec("WorldMapFrame:Hide(); assert(not WorldMapFrame:IsShown())")
        .unwrap();
    let hidden = std::mem::take(&mut env.state().borrow_mut().emote_requests);
    assert_eq!(
        (shown, hidden),
        (vec![EmoteRequest::Read], vec![EmoteRequest::Cancel])
    );
}
