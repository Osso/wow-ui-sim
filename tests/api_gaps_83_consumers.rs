#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::item_spell::item_equip::{
    EquipConfirmation, EquipSource, OwnedItemEquipInputs, PendingEquip,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, QuestRewardCurrency, SpellFlyoutInfo, SpellFlyoutSlot};

fn seed_equip_item(env: &WowLuaEnv, slot: i32, id: u32) {
    env.state().borrow_mut().bag_items.insert(
        (0, slot),
        BagItem {
            item_id: id,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
            owned_identity: Some(u64::from(id)),
        },
    );
}

fn seed_pending_equip(env: &WowLuaEnv, slot: i32, id: u32) {
    seed_equip_item(env, slot, id);
    env.state()
        .borrow_mut()
        .item_equip
        .confirmations
        .push(Some(PendingEquip {
            identity: u64::from(id),
            item_id: id,
            source: EquipSource::Bag(0, slot),
            destination: Some(16),
            confirmation: EquipConfirmation::Bind,
        }));
}

prefork_full_ui_case! {
fn equip_accept_equips_the_item_selected_by_the_confirmation(env: &WowLuaEnv) {
    seed_pending_equip(env, 7, 25);
    seed_pending_equip(env, 8, 36);
    for (token, slot, id) in [(1, 8, 36), (0, 7, 25)] {
        env.exec(&format!("local p = StaticPopupDialogs.EQUIP_BIND; local d = {{slot={token}}}; p.OnAccept(nil, d); p.OnHide(nil, d)")).unwrap();
        let sim = env.state().borrow();
        let request = sim.item_equip.requests.last().expect("one equip request");
        assert_eq!((request.source, request.item_id), (EquipSource::Bag(0, slot), id));
        assert_eq!(sim.player.equipped_items[&16].item_id, id);
        assert!(!sim.item_equip.is_locked(Some(u64::from(id))));
    }
    assert_eq!(env.state().borrow().item_equip.requests.len(), 2);
}
}

prefork_full_ui_case! {
fn equip_cancel_clears_only_a_matching_held_item(env: &WowLuaEnv) {
    seed_pending_equip(env, 7, 25);
    seed_pending_equip(env, 8, 36);
    env.exec(r#"
        local popup = StaticPopupDialogs.EQUIP_BIND
        C_Container.PickupContainerItem(0, 7)
        popup.OnCancel(nil, {slot=1})
        assert(select(2, GetCursorInfo()) == 25)
        popup.OnCancel(nil, {slot=0})
        assert(not CursorHasItem())
        popup.OnHide(nil, {slot=0})
        C_Container.PickupContainerItem(0, 8)
        popup.OnAccept(nil, {slot=1})
        assert(select(2, GetCursorInfo()) == 36)
    "#).unwrap();
    assert!(env.state().borrow().item_equip.requests.is_empty());
}
}

fn seed_conversion(env: &WowLuaEnv, slot: i32, id: u32) {
    seed_equip_item(env, slot, id);
    env.state().borrow_mut().item_equip.inputs.insert(
        u64::from(id),
        OwnedItemEquipInputs {
            account_conversion: true,
            confirmation_eligible: Some(false),
            ..Default::default()
        },
    );
    env.exec(&format!(
        "C_Item.EquipItemByName({id}); assert(C_Container.GetContainerItemInfo(0,{slot}).isLocked, 'conversion must lock item {id}')"
    ))
    .unwrap();
}

const CONVERSION_POPUP: &str = "StaticPopup_FindVisible('CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM')";

fn click_conversion_popup(env: &WowLuaEnv, button: u8) {
    env.exec(&format!("assert({CONVERSION_POPUP}, 'conversion confirmation'):GetButton{button}():Click(); assert(not {CONVERSION_POPUP}, 'confirmation must close')")).unwrap();
}

prefork_full_ui_case! {
fn bind_conversion_accepts_the_locked_owned_item(env: &WowLuaEnv) {
    for (slot, id) in [(7, 25), (8, 36)] {
        seed_conversion(env, slot, id);
        click_conversion_popup(env, 1);
        env.exec(&format!("assert(not C_Container.GetContainerItemInfo(0, {slot}).isLocked); assert(not CursorHasItem())")).unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.item_equip.conversion_requests.last(), Some(&u64::from(id)));
    }
    let sim = env.state().borrow();
    assert_eq!(sim.item_equip.conversion_requests.len(), 2);
    assert!(sim.item_equip.requests.is_empty());
}
}

prefork_full_ui_case! {
fn bind_conversion_cancel_keeps_the_item_until_the_cursor_is_cleared(env: &WowLuaEnv) {
    for (slot, id) in [(7, 25), (8, 36)] {
        seed_conversion(env, slot, id);
        click_conversion_popup(env, 2);
        env.exec(&format!("assert(C_Container.GetContainerItemInfo(0, {slot}).isLocked); assert(CursorHasItem()); ClearCursor(); assert(not C_Container.GetContainerItemInfo(0, {slot}).isLocked); assert(not CursorHasItem())")).unwrap();
    }
    assert!(env.state().borrow().item_equip.requests.is_empty());
    assert!(env.state().borrow().item_equip.conversion_requests.is_empty());
}
}

prefork_full_ui_case! {
fn right_click_conversion_holds_the_item_so_the_popup_stays(env: &WowLuaEnv) {
    seed_equip_item(env, 7, 25);
    env.state().borrow_mut().item_equip.inputs.insert(
        25,
        OwnedItemEquipInputs {
            account_conversion: true,
            confirmation_eligible: Some(false),
            ..Default::default()
        },
    );
    env.exec(&format!("A_Admin.SetManualClock(100); C_Container.UseContainerItem(0, 7); A_Admin.AdvanceTime(.1); assert(CursorHasItem()); assert({CONVERSION_POPUP}, 'the popup stays')")).unwrap();
    click_conversion_popup(env, 1);
    env.exec("assert(not CursorHasItem()); assert(not C_Container.GetContainerItemInfo(0, 7).isLocked)").unwrap();
    assert_eq!(env.state().borrow().item_equip.conversion_requests, vec![25]);
}
}

const ARMOR_POPUP: &str = r#"
    local dialog = CreateFrame('Frame')
    local label = dialog:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
    label:SetText(EQUIP_NO_DROP)
    dialog.SetText = function(_, text) label:SetText(text) end
    StaticPopupDialogs.EQUIP_BIND.OnShow(dialog, {
        itemLocation = ItemLocation:CreateFromBagAndSlot(0, 9),
    })
    return label:GetText()
"#;

prefork_full_ui_case! {
fn equip_popup_warns_only_when_armor_is_not_preferred(env: &WowLuaEnv) {
    seed_equip_item(env, 9, 239045);
    let warning: String = env.eval("return NOT_BEST_ARMOR_TYPE_WARNING").unwrap();
    for (class, warns) in [(8, false), (1, true)] {
        env.state().borrow_mut().player.class_index = class;
        let label: String = env.eval(ARMOR_POPUP).unwrap();
        assert_eq!(label.contains(&warning), warns, "{label}");
    }
}
}

prefork_full_ui_case! {
fn interact_binding_routes_multiple_eligible_targets(env: &WowLuaEnv) {
    for name in ["Hana", "Nell"] {
        env.exec(&format!("A_Admin.SetTarget('{name}', 60, 1, false)")).unwrap();
        let guid = {
            let mut sim = env.state().borrow_mut();
            let target = sim.current_target.as_mut().unwrap();
            target.interaction.interactable = true;
            target.interaction.in_range = true;
            target.guid.clone()
        };
        env.exec("RunBinding('INTERACTTARGET', 'down')").unwrap();
        assert_eq!(env.state().borrow().last_interacted_guid.as_deref(), Some(guid.as_str()));
    }
}
}

prefork_full_ui_case! {
fn action_bar_tutorial_finds_only_a_matching_flyout_spell(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.action_flyout_ids.insert(1, 73);
    let slot = SpellFlyoutSlot { spell_id: 556, override_spell_id: 556, is_known: true, ..Default::default() };
    sim.spell_flyouts.insert(73, SpellFlyoutInfo { slots: vec![slot], ..Default::default() });
    drop(sim);
    env.exec("assert(TutorialHelper:GetActionButtonBySpellID(556) == ActionButton1); assert(TutorialHelper:GetActionButtonBySpellID(230987) == nil)").unwrap();
}
}

prefork_full_ui_case! {
fn channel_invite_cancel_declines_the_selected_channel(env: &WowLuaEnv) {
    let state = env.state();
    let names = ["Paths", "Portals"];
    state.borrow_mut().pending_chat_channel_invites.extend(names.map(str::to_owned));
    for (index, channel) in names.into_iter().enumerate() {
        env.exec(&format!("StaticPopupDialogs.CHAT_CHANNEL_INVITE.OnCancel(nil, '{channel}')")).unwrap();
        let pending = &state.borrow().pending_chat_channel_invites;
        assert_eq!(pending.len(), 1 - index);
        assert!(!pending.contains(channel));
    }
    assert!(state.borrow().pending_chat_channel_invites.is_empty());
}
}

fn graphics_slider_projects(env: &WowLuaEnv, prefix: &str, preset: i32) -> (i32, i32) {
    env.eval(&format!(
        "Settings.GetSetting('{prefix}GRAPHICS_QUALITY'):SetValue({preset})
         return Settings.GetSetting('{prefix}SHADOW_QUALITY'):GetValue(),
                Settings.GetSetting('{prefix}LIQUID_DETAIL'):GetValue()"
    ))
    .unwrap()
}

prefork_full_ui_case! {
fn graphics_slider_applies_two_stock_presets_to_shadow_and_liquid(env: &WowLuaEnv) {
    let actual = ["PROXY_", "PROXY_RAID_"].map(|prefix| {
        [2, 9].map(|preset| graphics_slider_projects(env, prefix, preset))
    });
    assert_eq!(actual, [[(0, 1), (5, 3)]; 2], "normal and raid shadow/liquid at indices 2 and 9");
}
}

prefork_full_ui_case! {
fn graphics_preset_miss_preserves_return_counts(env: &WowLuaEnv) {
    env.exec(r#"
        local get = GetGraphicsCVarValueForQualityLevel
        assert(select('#', get('unknownSetting', 3)) == 1)
        assert(get('unknownSetting', 3) == 0)
        assert(get('graphicsShadowQuality', 3, true) == 0)
        assert(get('raidGraphicsShadowQuality', 3) == 0)
        assert(select('#', get('graphicsShadowQuality', -1)) == 0)
        assert(select('#', get('raidGraphicsShadowQuality', 10, true)) == 0)
    "#).unwrap();
}
}

const QUEST_CHOICES: &str = r#"
    local reward = {name='Mantle of Ceremonial Ascension', texture=1875085,
        count=1, quality=3, isUsable=true, itemID=239045}
    reward.texture = 'Interface\\Icons\\INV_Misc_Coin_01'
    A_Admin.SetQuestLogRewardItems(80000, {reward})
    A_Admin.SetQuestRewardChoices(80000, {reward})
    QuestInfoFrame.questLog = true
    QuestInfoFrame.rewardsFrame = QuestInfoRewardsFrame
    function ChoiceObjectType()
        QuestInfo_ShowRewards()
        for _, button in ipairs(QuestInfoRewardsFrame.RewardButtons) do
            if button:IsShown() and button.type == 'choice' then return button.objectType end
        end
    end
"#;

prefork_full_ui_case! {
fn quest_log_switches_an_item_choice_to_a_currency_choice(env: &WowLuaEnv) {
    env.state().borrow_mut().selected_quest_log_id = Some(80000);
    env.exec(QUEST_CHOICES).unwrap();
    let item: String = env.eval("return ChoiceObjectType()").unwrap();
    assert_eq!(item, "item");
    env.state().borrow_mut().quest_log_entries.currency_reward_choices.insert((80000, 1), QuestRewardCurrency {
        currency_id: 1166, name: "Timewarped Badge".into(), texture: "Interface\\Icons\\INV_Misc_Coin_01".into(),
        total_reward_amount: 7, base_reward_amount: Some(7),
    });
    let currency: String = env.eval("return ChoiceObjectType()").unwrap();
    assert_eq!(currency, "currency");
}
}

// Retail publication tests for existing state models.
fn lane84_item(id: u32, identity: u64) -> BagItem {
    BagItem {
        owned_identity: Some(identity),
        item_id: id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

const REFUND_POPUP: &str = r#"
    MerchantFrame.refundBag, MerchantFrame.refundSlot, MerchantFrame.refundItemEquipped = 1, REFUND_SLOT, false
    StackSplitFrame:Show()
    StaticPopupDialogs.CONFIRM_REFUND_TOKEN_ITEM.OnAccept(nil, nil)
    assert(not StackSplitFrame:IsShown())
"#;

prefork_full_ui_case! {
fn lane84_merchant_refund_confirmation_credits_selected_purchase(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
    env.exec("A_Admin.OpenMerchant()").unwrap();
    for (slot, id, price) in [(1, 7005, 273), (2, 5956, 618)] {
        let identity = u64::from(id);
        let mut sim = env.state().borrow_mut();
        sim.bag_items.insert((1, slot), lane84_item(id, identity));
        sim.purchase_inputs.containers.insert((0, slot - 1), identity);
        sim.purchase_inputs.container_counts.insert(0, 2);
        sim.purchase_inputs.records.insert(identity, PurchaseRecord { money: price, ..Default::default() });
    }
    for (slot, price) in [(2, 618), (1, 273)] {
        let before: i64 = env.eval("return GetMoney()").unwrap();
        env.exec(&format!("REFUND_SLOT = {slot}")).unwrap();
        env.exec(REFUND_POPUP).unwrap();
        let after: i64 = env.eval("return GetMoney()").unwrap();
        assert_eq!(after, before + i64::try_from(price).unwrap());
        assert!(!env.state().borrow().bag_items.contains_key(&(1, slot)));
    }
}

}

const BAG_HOVER_SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 2840, 2)
    A_Admin.OpenMerchant()
    OpenBackpack()
    function Gap25Hover(slot)
        local button = assert(ContainerFrameUtil_GetItemButtonAndContainer(0, slot), 'original bag slot')
        button:OnEnter()
    end
"#;

prefork_full_ui_case! {
fn lane84_merchant_bag_hover_distinguishes_sale_from_empty_slot(env: &WowLuaEnv) {
    env.exec(BAG_HOVER_SETUP).unwrap();
    let pointer = env.state().borrow().cursor_storage.presentation_display;
    env.exec("Gap25Hover(2)").unwrap();
    assert_eq!(
        env.state().borrow().cursor_storage.presentation_display,
        pointer
    );
    env.exec("Gap25Hover(1)").unwrap();
    assert_eq!(env.state().borrow().cursor_storage.presentation_display, 3);
    env.exec("Gap25Hover(2)").unwrap();
    assert_eq!(env.state().borrow().cursor_storage.presentation_display, 3);
    env.exec(
        "assert(C_Container.GetContainerItemInfo(0,1).stackCount == 2 and GetCursorInfo() == nil)",
    )
    .unwrap();
}

}

const CURSOR_SALE: &str = r#"
    A_Admin.SetMoney(1000)
    A_Admin.OpenMerchant()
    local popup = assert(StaticPopupDialogs.CONFIRM_MERCHANT_TRADE_TIMER_REMOVAL)
    local itemID = 2840
    local unitPrice = select(11, C_Item.GetItemInfo(itemID))
    assert(unitPrice > 0, "the fixture must have a catalog sell price")
    for _, quantity in ipairs({2, 3}) do
        A_Admin.AddBagItem(0, 1, itemID, quantity)
        local price = unitPrice * quantity
        local beforeMoney, beforeCount = GetMoney(), GetNumBuybackItems()
        C_Container.PickupContainerItem(0, 1)
        assert(CursorHasItem())
        popup.OnAccept(nil, nil)
        assert(not CursorHasItem() and GetMoney() == beforeMoney + price, "sale did not settle")
        assert(GetNumBuybackItems() == beforeCount + 1)
        local _, _, boughtPrice, boughtCount = GetBuybackItemInfo(beforeCount + 1)
        assert(boughtPrice == price and boughtCount == quantity)
    end
"#;

prefork_full_ui_case! {
fn lane84_merchant_confirmation_sells_distinct_cursor_stacks(env: &WowLuaEnv) {
    env.exec(CURSOR_SALE).unwrap();
}
}

const REMOVE_RECRUIT: &str = r#"
    local popup = assert(StaticPopup_Show('CONFIRM_RAF_REMOVE_RECRUIT', 'Recruit', nil, %GUID%))
    local yes, edit = popup:GetButton1(), popup:GetEditBox()
    local changed = StaticPopupDialogs.CONFIRM_RAF_REMOVE_RECRUIT.EditBoxOnTextChanged
    assert(popup:IsShown() and not yes:IsEnabled())
    edit:SetText('wrong')
    changed(edit)
    assert(not yes:IsEnabled())
    edit:SetText(REMOVE_RECRUIT_CONFIRM_STRING)
    changed(edit)
    assert(yes:IsEnabled())
    yes:Click()
    assert(not popup:IsShown())
"#;

prefork_full_ui_case! {
fn lane84_raf_confirmation_removes_selected_recruit(env: &WowLuaEnv) {
    let first = "WowAccount-1001-1";
    let second = "WowAccount-2002-2";
    env.state().borrow_mut().raf_recruit_accounts = [first.into(), second.into()].into();
    for guid in [first, second] {
        env.exec(&REMOVE_RECRUIT.replace("%GUID%", &format!("{guid:?}"))).unwrap();
        assert!(!env.state().borrow().raf_recruit_accounts.contains(guid));
        if guid == first {
            assert!(env.state().borrow().raf_recruit_accounts.contains(second));
        }
    }
}
}

const ORDER_MAIL: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.OpenMailbox()
    A_Admin.AdvanceTime(.9)
    for index, message in ipairs({CRAFTING_ORDER_MAIL_CANCELED_BODY, CRAFTING_ORDER_MAIL_EXPIRED_BODY}) do
        local button = assert(_G['MailItem'..index..'Button'])
        button:SetChecked(true)
        InboxFrame_OnClick(button, index)
        assert(OpenMailFrame:IsVisible() and ConsortiumMailFrame:IsShown())
        assert(ConsortiumMailFrame.OpeningText:GetText() == message)
        OpenMailFrame:Hide()
    end
"#;

prefork_full_ui_case! {
fn lane84_inbox_displays_canceled_and_expired_crafting_orders(env: &WowLuaEnv) {
    env.exec("A_Admin.ClearInbox(); A_Admin.AddMail('Consortium', 'An order was canceled', ''); A_Admin.AddMail('Consortium', 'An order expired', '')").unwrap();
    for (index, reason) in [(0, "Cancel"), (1, "Expire")] {
        let reason = env
            .eval::<i32>(&format!("return Enum.RcoCloseReason.{reason}"))
            .unwrap();
        env.state().borrow_mut().player.inbox[index].crafting_order =
            Some(wow_ui_sim::lua_api::state::CraftingOrderMail {
                reason,
                recipe_name: "Expedition tools".into(),
                ..Default::default()
            });
    }
    env.exec(ORDER_MAIL).unwrap();
}
}

const LANE84_OFFER_ROWS: &str = r#"
    QuestInfo_Display(QUEST_TEMPLATE_REWARD, QuestRewardScrollChildFrame, QuestFrameCompleteQuestButton, QuestFrame_GetMaterial())
    local shown = {}
    for _, row in ipairs(QuestInfoFrame.rewardsFrame.RewardButtons) do
        if row:IsShown() and row.type == 'choice' and row.objectType == 'currency' then
            shown[row.currencyInfo.currencyID] = tonumber(row.Count:GetText())
        end
    end
    assert(shown[1166] == 5 and shown[515] == 9, 'offer must show both supplied currency choices')
"#;

prefork_full_ui_case! {
fn lane84_quest_offer_displays_two_currency_choices(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::quest_readiness::QuestDialogPhase;
    use wow_ui_sim::lua_api::state::GossipQuestRow;
    let mut sim = env.state().borrow_mut();
    sim.selected_quest_log_id = Some(80000);
    sim.gossip.active = true;
    sim.gossip.active_quests = vec![GossipQuestRow { quest_id: 80000, ..Default::default() }];
    sim.quest_log_entries.readiness.dialog = Some((80000, QuestDialogPhase::Rewards));
    for (index, currency, name, amount) in [(1,1166,"Timewarped Badge",5),(2,515,"Darkmoon Prize Ticket",9)] {
        sim.quest_log_entries.currency_reward_choices.insert((80000,index), QuestRewardCurrency {
            currency_id: currency, name: name.into(), texture: String::new(), total_reward_amount: amount, base_reward_amount: Some(amount),
        });
    }
    drop(sim);
    env.exec(LANE84_OFFER_ROWS).unwrap();
}
}

prefork_full_ui_case! {
fn lane84_raid_redirect_selects_exact_map_and_difficulty(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetRaidDifficultyRedirects({
            {mapID=533,difficultyID=3,redirectedDifficultyID=9},
            {mapID=249,difficultyID=3,redirectedDifficultyID=4},
        })
        assert(C_RaidLocks.GetRedirectedDifficultyID(533,3) == 9)
        assert(C_RaidLocks.GetRedirectedDifficultyID(249,3) == 4)
        assert(C_RaidLocks.GetRedirectedDifficultyID(533,4) == 4)
    "#).unwrap();
}
}

const LANE84_PET_LINKS: &str = r#"
    local seen, count = {}, 0
    for i = 1, C_PetJournal.GetNumPets() do
        local _, species, owned = C_PetJournal.GetPetInfoByIndex(i)
        if owned and not seen[species] then
            local link = C_PetJournal.GetNonBattlePetLinkByIndex(i)
            assert(link:find('|Hnonbattlepet:'..species..'|h', 1, true), link)
            seen[species] = true
            count = count + 1
            if count == 2 then return end
        end
    end
    error('expected two catalog species')
"#;

prefork_full_ui_case! {
fn lane84_nonbattlepet_link_distinguishes_catalog_rows(env: &WowLuaEnv) {
    env.exec(LANE84_PET_LINKS).unwrap();
}
}

prefork_full_ui_case! {
fn lane84_combat_logging_reads_toggle_and_advanced_cvar(env: &WowLuaEnv) {
    env.exec(r#"
        LoggingCombat(false)
        SetCVar('advancedCombatLogging', 0)
        local enabled, advanced = C_ChatInfo.IsLoggingCombat()
        assert(enabled == false and advanced == false)
        LoggingCombat(true)
        SetCVar('advancedCombatLogging', 1)
        enabled, advanced = C_ChatInfo.IsLoggingCombat()
        assert(enabled == true and advanced == true)
        LoggingCombat(false)
    "#).unwrap();
}
}

const LANE84_TRANSFER_SETUP: &str = r#"
    A_Admin.SetAccountCurrencyTransferEnabled(true)
    A_Admin.SetCurrencyTransferRules(1560, {award_condition_met=true, quantity_cap_reached=false, weekly_cap_reached=false})
    C_CurrencyInfo.RequestCurrencyDataForAccountCharacters()
    A_Admin.SetAccountCharacterCurrencyData(1560, {{characterGUID='Player-2-00000002', characterName='Source',fullCharacterName='Source-Realm',quantity=100}})
"#;

prefork_full_ui_case! {
fn lane84_currency_transfer_confirmation_moves_two_amounts(env: &WowLuaEnv) {
    env.exec(LANE84_TRANSFER_SETUP).unwrap();
    env.complete_account_currency_request(Vec::new()).unwrap();
    env.state().borrow_mut().currency_info.get_mut(&1560).unwrap().quantity = 0;
    for quantity in [10, 20] {
        let before: i32 = env.eval("return C_CurrencyInfo.GetCurrencyInfo(1560).quantity").unwrap();
        env.exec(&format!("local menu = CurrencyTransferMenu; menu:OnCurrencyTransferRequested(1560); menu.Content.AmountSelector.InputBox:SetNumber({quantity}); menu.Content.AmountSelector:ValidateAndSetValue(); assert(menu:GetRequestedCurrencyTransferAmount() == {quantity}); assert(menu.Content.ConfirmButton:IsEnabled()); menu.Content.ConfirmButton:Click()")).unwrap();
        let after: i32 = env.eval("return C_CurrencyInfo.GetCurrencyInfo(1560).quantity").unwrap();
        assert_eq!(after, before + quantity);
    }
}
}
