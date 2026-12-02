#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

fn run_consumer(script: &'static str) {
    crate::common::with_timeout(120, move || game_env().exec(script).unwrap());
}

const LOOT: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearLoot()
A_Admin.AddLootItem(1728, 1)
A_Admin.AddLootItem(2840, 8)
A_Admin.FireEvent('LOOT_OPENED', false)
OpenBackpack()
local function clickSlot(slot)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and f.GetSlotIndex and f.Item and f:GetSlotIndex()==slot then
            f.Item:Click(); return
        end
        f = EnumerateFrames(f)
    end
    error('original loot row missing')
end
assert(C_Item.GetItemCount(1728)==0 and C_Item.GetItemCount(2840)==0)
clickSlot(1)
assert(GetNumLootItems()==1 and C_Item.GetItemCount(1728)==1)
assert(GetLootSlotLink(1)==nil and GetLootSlotLink(2)~=nil)
clickSlot(2)
assert(GetNumLootItems()==0 and C_Item.GetItemCount(2840)==8)
"#;

#[test]
fn loot_claim_reaches_bag() { run_consumer(LOOT); }

const MAIL: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearInbox()
A_Admin.SetMoney(500)
A_Admin.AddMail('Sender','First','Body',12345,{{item_id=1728,count=1},{item_id=2840,count=8}},12)
A_Admin.AddMail('Sender','Second','Body',9876,{},12)
A_Admin.OpenMailbox()
MailItem1Button:Click()
assert(OpenMailFrame:IsVisible())
OpenMailAttachmentButton1:Click()
assert(C_Item.GetItemCount(1728)==1)
OpenMailAttachmentButton1:Click()
assert(C_Item.GetItemCount(2840)==8)
OpenMailMoneyButton:Click()
assert(GetMoney()==12845)
CloseMail()
A_Admin.OpenMailbox()
MailItem2Button:Click()
OpenMailMoneyButton:Click()
assert(GetMoney()==22721)
"#;

#[test]
fn inbox_claim_reaches_bag_and_balance() { run_consumer(MAIL); }

const TRADE: &str = r#"
A_Admin.SetTarget('Audit Partner',20,8,false)
A_Admin.RequestTrade('Audit Partner')
assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
A_Admin.AddBagItem(0,5,1728,1)
A_Admin.AddBagItem(0,6,2840,8)
C_Container.PickupContainerItem(0,5)
TradePlayerItem1ItemButton:Click()
assert(TradePlayerItem1Name:GetText()==C_Item.GetItemNameByID(1728))
C_Container.PickupContainerItem(0,6)
TradePlayerItem2ItemButton:Click()
assert(TradePlayerItem2Name:GetText()==C_Item.GetItemNameByID(2840))
"#;

#[test]
fn trade_placement_refreshes_original_names() { run_consumer(TRADE); }

const BANK: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearGuildBank()
A_Admin.ClearGuildBankTabs()
A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,2,2,false)
A_Admin.AddGuildBankItem(1,1,1728,1)
A_Admin.AddGuildBankItem(1,2,2840,8)
A_Admin.OpenGuildBank()
local function withdraw(slot)
    local f = EnumerateFrames()
    while f do
        if f:IsVisible() and f:GetID()==slot and f.OnClick==GuildBankItemButtonMixin.OnClick then
            f:Click('RightButton'); return
        end
        f=EnumerateFrames(f)
    end
    error('original guild bank slot missing')
end
withdraw(1)
assert(GetGuildBankItemLink(1,1)==nil and C_Item.GetItemCount(1728)==1)
withdraw(2)
assert(GetGuildBankItemLink(1,2)==nil and C_Item.GetItemCount(2840)==8)
assert(select(6,GetGuildBankTabInfo(1))==0)
"#;

#[test]
fn guild_bank_withdrawal_reaches_player_bags() { run_consumer(BANK); }

const POWER: &str = r#"
local function check(kind, current, maximum)
    assert(UnitPowerType('player')==kind)
    assert(UnitPower('player')==current and UnitPowerMax('player')==maximum)
    local low, high=PlayerFrame.manabar:GetMinMaxValues()
    assert(low==0 and high==maximum)
    assert(PlayerFrame.manabar:GetValue()==current)
end
A_Admin.SetPlayerClass(1)
check(1,0,100)
A_Admin.SetPlayerClass(4)
check(3,100,100)
A_Admin.SetPlayerClass(11)
local mana, maxMana=UnitPower('player'),UnitPowerMax('player')
StanceButton1:Click()
check(1,0,100)
StanceButton3:Click()
check(3,100,100)
StanceButton3:Click()
check(0,mana,maxMana)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn class_and_form_change_original_power_bar() { run_consumer(POWER); }

const BUYOUT: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.ClearInbox()
A_Admin.ClearAuctionBrowseResults()
A_Admin.ClearAuctionItemSearchResults()
A_Admin.SetMoney(500000)
A_Admin.AddAuctionBrowseResult(1728,29,2500,2,false,7001)
A_Admin.AddAuctionItemSearchResult(1728,29,101,1,1000,1100,2500,1,1800,'SellerOne')
A_Admin.AddAuctionItemSearchResult(1728,29,102,2,1200,1300,2700,2,3600,'SellerTwo')
ShowAuctionHouseFrame()
AuctionHouseFrame.SearchBar.SearchButton:Click()
A_Admin.AdvanceTime(0)
local function clickRow(matches)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f.rowData and f.Click and matches(f.rowData) then
            f:Click('LeftButton'); return
        end
        f=EnumerateFrames(f)
    end
    error('original auction row missing')
end
clickRow(function(row) return row.itemKey and row.itemKey.itemID==1728 end)
local key=C_AuctionHouse.MakeItemKey(1728,29)
local function buy(id, price, count)
    clickRow(function(row) return row.auctionID==id end)
    local button=AuctionHouseFrame.ItemBuyFrame.BuyoutFrame.BuyoutButton
    assert(button:IsEnabled())
    button:Click()
    local popup=assert(StaticPopup_FindVisible('BUYOUT_AUCTION'))
    popup:GetButton1():Click()
    A_Admin.AdvanceTime(0)
    assert(not popup:IsVisible())
    assert(GetMoney()==price and C_AuctionHouse.GetNumItemSearchResults(key)==count)
end
buy(101,497500,1)
buy(102,494800,0)
assert(GetInboxNumItems()==2)
local _,_,_,quantity1=GetInboxItem(1,1)
local _,_,_,quantity2=GetInboxItem(2,1)
assert(quantity1==1 and quantity2==2)
"#;

#[test]
fn buyout_closes_confirmation_and_delivers_mail() { run_consumer(BUYOUT); }

const DESCRIPTION: &str = r#"
local function hover(spell, amount)
    A_Admin.SetActionSlot(1,spell)
    local f=ActionButton1
    assert(f:IsVisible())
    f:GetScript('OnEnter')(f,true)
    local found=false
    for i=1,GameTooltip:NumLines() do
        local text=_G['GameTooltipTextLeft'..i]:GetText() or ''
        assert(not text:find(amount..amount,1,true))
        if text:find(amount,1,true) then found=true end
    end
    assert(found,'original action tooltip missing heal amount '..amount)
    GameTooltip:Hide()
end
hover(19750,'20000')
hover(82326,'35000')
"#;

#[test]
fn action_tooltip_selects_one_healing_alternative() { run_consumer(DESCRIPTION); }
