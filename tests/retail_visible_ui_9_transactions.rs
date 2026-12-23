#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const UI: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    A_Admin.ClearBags()
    A_Admin.SetMoney(500000)
    local function tick() A_Admin.AdvanceTime(.6) end
    local function bagButton(bag, slot)
        local button = EnumerateFrames()
        while button do
            if button:IsVisible() and button.GetItemLocation and button.GetBagID
                and button:GetBagID() == bag and button:GetID() == slot then return button end
            button = EnumerateFrames(button)
        end
        error('visible original bag slot missing: '..bag..':'..slot)
    end
    local function stack(bag, slot, item, count)
        local info = C_Container.GetContainerItemInfo(bag, slot)
        assert(info and info.itemID == item and info.stackCount == count,
            ('expected %d x %d in %d:%d'):format(item, count, bag, slot))
    end
    local function empty(bag, slot)
        assert(not C_Container.GetContainerItemID(bag, slot), 'source slot was not cleared')
    end
"#;

fn replay(env: &WowLuaEnv, script: &str) {
    env.exec(&format!("{UI}{script}")).unwrap();
}

prefork_full_ui_case! {
fn trade_cancel_restores_two_offered_stacks(env: &WowLuaEnv) {
    replay(env, TRADE);
}
}

const TRADE: &str = r#"
    A_Admin.SetTarget('Audit Partner',20,8,false)
    A_Admin.RequestTrade('Audit Partner')
    assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
    for i, fixture in ipairs({{1728,1},{2840,8}}) do
        A_Admin.AddBagItem(0, i+4, fixture[1], fixture[2])
        if i == 1 then A_Admin.SetBagItemDurability(0,i+4,25,100) end
        C_Container.PickupContainerItem(0, i+4)
        _G['TradePlayerItem'..i..'ItemButton']:Click()
        assert(_G['TradePlayerItem'..i..'Name']:GetText() == C_Item.GetItemNameByID(fixture[1]))
        empty(0, i+4)
    end
    TradeFrameCancelButton:Click(); tick()
    assert(not TradeFrame:IsVisible() and not GetCursorInfo())
    stack(0,5,1728,1)
    stack(0,6,2840,8)
    assert(C_Container.GetContainerItemDurability(0,5) == 25)
"#;

prefork_full_ui_case! {
fn auction_post_removes_two_bag_items_and_pays_deposit(env: &WowLuaEnv) {
    replay(env, AUCTION);
}
}

const AUCTION: &str = r#"
    ShowAuctionHouseFrame()
    local panel = AuctionHouseFrame
    panel.SellTab:Click(); OpenBackpack(); tick()
    local total = C_AuctionHouse.GetNumOwnedAuctions()
    for i, id in ipairs({1728,2852}) do
        local slot = i + 4
        A_Admin.AddBagItem(0,slot,id,1); tick()
        bagButton(0,slot):Click('RightButton'); tick()
        local sell = panel.ItemSellFrame
        assert(sell:IsVisible() and sell:GetItem())
        sell.PriceInput:SetAmount(2500*i); tick()
        local before, deposit = GetMoney(), sell:GetDepositAmount()
        assert(sell.PostButton:IsEnabled())
        sell.PostButton:Click(); tick()
        assert(C_AuctionHouse.GetNumOwnedAuctions() == total+i)
        assert(GetMoney() == before-deposit)
        empty(0,slot)
    end
"#;

prefork_full_ui_case! {
fn mail_send_and_claim_conserve_two_copper_amounts(env: &WowLuaEnv) {
    replay(env, MAIL);
}
}

const MAIL: &str = r#"
    A_Admin.ClearInbox()
    A_Admin.OpenMailbox()
    for i, amount in ipairs({12345,23456}) do
        MailFrameTab2:Click()
        SendMailNameEditBox:SetText('Auditreceiver')
        SendMailSubjectEditBox:SetText('Audit cash')
        MoneyInputFrame_SetCopper(SendMailMoney,amount)
        SendMailSendMoneyButton:SetChecked(true); tick()
        local before, postage = GetMoney(), GetSendMailPrice()
        assert(SendMailMailButton:IsEnabled())
        SendMailMailButton:Click(); tick()
        assert(GetMoney() == before-amount-postage, 'sender not debited')
        MailFrameTab1:Click()
        assert(GetInboxNumItems() == i)
        _G['MailItem'..i..'Button']:Click()
        assert(OpenMailMoneyButton:IsVisible())
        OpenMailMoneyButton:Click(); tick()
        assert(GetMoney() == before-postage, 'claim did not restore sent copper')
    end
"#;

prefork_full_ui_case! {
fn send_button_with_refused_money_sends_the_item_alone(env: &WowLuaEnv) {
    replay(env, MAIL_REFUSED_MONEY);
}
}

// The original Send button does not read the result of `SetSendMailMoney`.
const MAIL_REFUSED_MONEY: &str = r#"
    A_Admin.ClearInbox()
    A_Admin.SetMoney(1000000)
    A_Admin.AddBagItem(0, 5, 2840, 8)
    A_Admin.OpenMailbox()
    MailFrameTab2:Click()
    C_Container.PickupContainerItem(0, 5)
    ClickSendMailItemButton(1)
    SendMailNameEditBox:SetText('Auditreceiver')
    SendMailSubjectEditBox:SetText('Audit item')
    MoneyInputFrame_SetCopper(SendMailMoney, 2000000)
    SendMailSendMoneyButton:SetChecked(true); tick()
    SendMailMailButton:Click(); tick()
    assert(GetMoney() == 1000000 - 30, 'only the postage is paid')
    local money = select(5, GetInboxHeaderInfo(1))
    assert(GetInboxNumItems() == 1 and money == 0, 'the letter has no money')
    assert(select(2, GetInboxItem(1, 1)) == 2840 and not HasSendMailItem(1))
"#;

const BANK: &str = r#"
    local character, account = Enum.BankType.Character, Enum.BankType.Account
    local charBag, accountBag = Enum.BagIndex.CharacterBankTab_1, Enum.BagIndex.AccountBankTab_1
    local function rows(id,name)
        return {{ID=id,name=name,icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}}
    end
    A_Admin.SetBankViewableTypes({character,account})
    A_Admin.SetPurchasedBankTabData(character, rows(charBag,'Character'))
    A_Admin.SetPurchasedBankTabData(account, rows(accountBag,'Warband'))
    A_Admin.SetBankAccess(character,'{"maximumTabs":3}')
    A_Admin.SetBankAccess(account,'{"maximumTabs":3,"autoDeposit":true,"disallowedItemIds":[117]}')
    local function openBank()
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
        tick()
        assert(BankFrame:IsVisible() and BankFrame:GetActiveBankType() == character)
    end
"#;

prefork_full_ui_case! {
fn original_bank_sort_completes_two_distinct_requests(env: &WowLuaEnv) {
    replay(env, &format!("{BANK}{BANK_SORT}"));
}
}

const BANK_SORT: &str = r#"
    openBank()
    SetCVar('bankConfirmTabCleanUp','0')
    for _, slots in ipairs({{2,5,8},{9,4,7}}) do
        A_Admin.ClearBags()
        A_Admin.AddBagItem(charBag,slots[1],1728,1)
        A_Admin.AddBagItem(charBag,slots[2],2840,8)
        A_Admin.AddBagItem(charBag,slots[3],2840,3)
        tick()
        local button=BankFrame.BankPanel.AutoSortButton
        assert(button:IsVisible() and button:IsEnabled())
        button:Click()
        stack(charBag,slots[1],1728,1); empty(charBag,1)
        tick()
        stack(charBag,1,1728,1)
        local second,third = C_Container.GetContainerItemInfo(charBag,2),C_Container.GetContainerItemInfo(charBag,3)
        assert(second.itemID == 2840 and third.itemID == 2840 and second.stackCount+third.stackCount == 11)
        for i=4,9 do empty(charBag,i) end
    end
"#;

prefork_full_ui_case! {
fn character_bank_right_click_moves_two_stacks_both_ways(env: &WowLuaEnv) {
    replay(env, &format!("{BANK}{CHARACTER_BANK}"));
}
}

const CHARACTER_BANK: &str = r#"
    A_Admin.AddBagItem(charBag, 2, 1728, 1)
    A_Admin.AddBagItem(charBag, 3, 2840, 8)
    openBank()
    for i, fixture in ipairs({{1728,1},{2840,8}}) do
        local button = assert(BankFrame.BankPanel:FindItemButtonByContainerSlotID(i+1))
        assert(button:IsVisible())
        button:Click('RightButton'); tick()
        empty(charBag,i+1)
        stack(0,i,fixture[1],fixture[2])
    end
    for i, fixture in ipairs({{1728,1},{2840,8}}) do
        bagButton(0,i):Click('RightButton'); tick()
        empty(0,i)
        stack(charBag,i,fixture[1],fixture[2])
    end
"#;

prefork_full_ui_case! {
fn warband_button_deposits_reagents_only_when_included(env: &WowLuaEnv) {
    replay(env, &format!("{BANK}{WARBAND}"));
}
}

const WARBAND: &str = r#"
    A_Admin.AddBagItem(0,5,2840,8)
    A_Admin.AddBagItem(0,6,2835,13)
    A_Admin.AddBagItem(0,7,117,4)
    openBank()
    BankFrame:GetTabButton(BankFrame.accountBankTabID):Click(); tick()
    local frame = BankFrame.BankPanel.AutoDepositFrame
    assert(frame.DepositButton:IsEnabled() and frame.IncludeReagentsCheckbox:IsEnabled())
    if frame.IncludeReagentsCheckbox:GetChecked() then frame.IncludeReagentsCheckbox:Click() end
    frame.DepositButton:Click(); tick()
    stack(0,5,2840,8); stack(0,6,2835,13)
    frame.IncludeReagentsCheckbox:Click()
    assert(frame.IncludeReagentsCheckbox:GetChecked())
    frame.DepositButton:Click(); tick()
    empty(0,5); empty(0,6)
    stack(accountBag,1,2840,8); stack(accountBag,2,2835,13)
    stack(0,7,117,4)
"#;

prefork_full_ui_case! {
fn repair_all_charges_distinct_quotes_and_restores_durability(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::merchant_repair::{RepairItemKeys, RepairCostRow, RepairPricing};
    let mut pricing = RepairPricing::default();
    pricing.item_keys.insert(1728, RepairItemKeys {cost: 1, stored_cost: 1, quality: 1});
    let mut row = RepairCostRow::default();
    row.weapon[7] = 1.0;
    pricing.costs.insert(1, row);
    pricing.quality.insert(1, 1.0);
    env.state().borrow_mut().merchant_repair_pricing = Some(pricing);
    replay(env, REPAIR);
}
}

const REPAIR: &str = r#"
    A_Admin.EquipItem(16,1728)
    local previous
    for _, current in ipairs({25,80}) do
        A_Admin.SetEquippedItemDurability(16,current,100)
        A_Admin.OpenMerchant(true); tick()
        local before = GetMoney()
        local cost, canRepair = GetRepairAllCost()
        assert(canRepair and cost > 0 and (not previous or cost < previous), 'bad quote')
        previous = cost
        assert(MerchantRepairAllButton:IsVisible() and MerchantRepairAllButton:IsEnabled())
        MerchantRepairAllButton:Click(); tick()
        assert(GetMoney() == before-cost and GetInventoryItemDurability(16) == 100)
        assert(GetRepairAllCost() == 0 and not MerchantRepairAllButton:IsEnabled())
        HideUIPanel(MerchantFrame); tick()
    end
"#;

prefork_full_ui_case! {
fn merchant_sale_and_buyback_conserve_distinct_stacks(env: &WowLuaEnv) {
    replay(env, MERCHANT);
}
}

const MERCHANT: &str = r#"
    A_Admin.SetMerchantItems({159,2840})
    A_Admin.SetMerchantOfferCost(1,25,{},{})
    A_Admin.OpenMerchant(true); OpenBackpack(); tick()
    for i, fixture in ipairs({{2840,8},{2835,13}}) do
        local id, count = unpack(fixture)
        local before, price = GetMoney(), select(11,C_Item.GetItemInfo(id))*count
        assert(price > 0)
        A_Admin.AddBagItem(0,i+4,id,count); tick()
        bagButton(0,i+4):Click('RightButton'); tick()
        empty(0,i+4)
        assert(GetMoney() == before+price and GetNumBuybackItems() == 1)
        MerchantFrameTab2:Click(); tick()
        assert(MerchantItem1ItemButton:IsVisible())
        MerchantItem1ItemButton:Click(); tick()
        assert(GetMoney() == before and GetNumBuybackItems() == 0 and C_Item.GetItemCount(id) == count)
        MerchantFrameTab1:Click(); tick()
    end
"#;

prefork_full_ui_case! {
fn guild_bank_left_click_deposits_two_owned_stacks(env: &WowLuaEnv) {
    replay(env, GUILD);
}
}

const GUILD: &str = r#"
    A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
    A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
    A_Admin.OpenGuildBank(); tick()
    for i, fixture in ipairs({{1728,1},{2840,8}}) do
        local slot, id, count = i+1, unpack(fixture)
        A_Admin.AddBagItem(0,i+4,id,count)
        C_Container.PickupContainerItem(0,i+4)
        local button = EnumerateFrames()
        while button and not (button:IsVisible() and button:GetID() == slot
            and button.OnClick == GuildBankItemButtonMixin.OnClick) do button = EnumerateFrames(button) end
        assert(button and button:IsEnabled() and not GetGuildBankItemLink(1,slot))
        button:Click('LeftButton'); tick()
        assert(not GetCursorInfo())
        assert(GetGuildBankItemLink(1,slot):find('item:'..id..':',1,true))
        assert(select(2,GetGuildBankItemInfo(1,slot)) == count)
        empty(0,i+4)
    end
"#;

prefork_full_ui_case! {
fn guild_bank_empty_tuple_and_original_rows(env: &WowLuaEnv) {
    replay(env, GUILD_EMPTY_ROWS);
}
}

const GUILD_EMPTY_ROWS: &str = r##"
    A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
    A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
    A_Admin.AddGuildBankItem(1,1,1728,1)
    A_Admin.AddGuildBankItem(1,2,2840,8)
    A_Admin.OpenGuildBank(); tick()
    for _, slot in ipairs({1,2}) do
        local button = GuildBankFrame.Columns[1].Buttons[slot]
        local texture,count,locked,filtered,quality = GetGuildBankItemInfo(1,slot)
        assert(texture and count > 0 and quality ~= nil and button:GetID() == slot)
        assert(select('#',GetGuildBankItemInfo(1,slot)) == 5 and GetItemButtonCount(button) == count)
        A_Admin.ClearGuildBank(); GuildBankFrame:Update(); tick()
        local emptyTexture, emptyCount, emptyLocked, emptyFiltered, emptyQuality = GetGuildBankItemInfo(1,slot)
        assert(select('#', GetGuildBankItemInfo(1,slot)) == 5 and emptyTexture == nil
            and emptyCount == 0 and emptyLocked == false and emptyFiltered == false and emptyQuality == nil,
            'empty guild bank tuple')
        assert(GetItemButtonCount(button) == 0 and not button.Count:IsShown())
        A_Admin.AddGuildBankItem(1,2,2840,8); GuildBankFrame:Update(); tick()
    end
"##;
