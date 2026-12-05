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
assert(not pcall(A_Admin.SetPlayerRoleOptions, true, false, true, 1), "booleans required")
A_Admin.SetPlayerRoleOptions(false, false, true, false)
assert(not AreClassRolesSoftSuggestions())
A_Admin.SetPartyLeader(1)
assert(InitiateRolePoll() == false and not RolePollPopup:IsShown(), "not the leader")
A_Admin.SetPartyLeader(0)
assert(InitiateRolePoll() == true and RolePollPopup:IsShown(), "ROLE_POLL_BEGIN opens the poll")
assert(not RolePollPopupRoleButtonTank:IsEnabled() and RolePollPopupRoleButtonDPS:IsEnabled(), "strict availability")
StaticPopupSpecial_Hide(RolePollPopup)
A_Admin.SetPlayerRoleOptions(false, true, true, true)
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
            FireEvent("TRADE_SHOW")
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
        dispatch_trade_accept_update(&env);
        env.exec("assert(TradeHighlightPlayer:IsShown() and not TradeHighlightRecipient:IsShown())").unwrap();
    }
}

#[cfg(feature = "client-retail")]
fn dispatch_trade_accept_update(env: &WowLuaEnv) {
    use wow_ui_sim::event::EventArg;
    let events = env.state().borrow_mut().events.drain();
    let event = events
        .iter()
        .find(|event| event.name == "TRADE_ACCEPT_UPDATE")
        .unwrap();
    let args: Vec<_> = event
        .args
        .iter()
        .map(|arg| match arg {
            EventArg::Number(number) => rilua::Val::Num(*number),
            _ => panic!("expected numeric accept state"),
        })
        .collect();
    env.fire_event_with_args(&event.name, &args).unwrap();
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
            A_Admin.SetProfessionSpecSkillLines({{skillLineID=164,configID=8101,specTabIDs={9101},currency={numAvailable=12,currencyName='Marks'}}})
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
                    customerNotes='', reagentInfos={{reagent={itemID=238528},quantity=1},{reagent={itemID=237366},quantity=2}}, craftingReagentItems={}})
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
