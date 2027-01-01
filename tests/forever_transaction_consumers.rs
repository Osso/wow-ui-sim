#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-wowforever")]
use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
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

/// Gamepad buttons without an action have action 0 and ask for its count on each bag change.
#[cfg(feature = "client-wowforever")]
#[test]
fn bag_change_with_empty_gamepad_buttons_gives_no_lua_error() {
    crate::common::with_timeout(120, || {
        let env = game_env();
        env.exec(
            r#"
            local button = GamepadMainActionBarFramePageUnitTopCenteredAnchorTopBarActionButton5
            assert(button.action == 0 and button:IsEventRegistered('BAG_UPDATE'))
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, 6948, 1)
            bagUpdates = 0
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('BAG_UPDATE')
            listener:SetScript('OnEvent', function() bagUpdates = bagUpdates + 1 end)
            "#,
        )
        .unwrap();
        clear_recorded_lua_errors(&env);
        env.exec(
            r#"
            C_Container.PickupContainerItem(0, 1)
            C_Container.PickupContainerItem(0, 2)
            assert(not CursorHasItem() and C_Container.GetContainerItemID(0, 2) == 6948)
            assert(bagUpdates > 0)
            "#,
        )
        .unwrap();
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    });
}

const LOOT: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearLoot()
A_Admin.AddLootItem(19168, 1)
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
assert(C_Item.GetItemCount(19168)==0 and C_Item.GetItemCount(2840)==0)
clickSlot(1)
assert(GetNumLootItems()==1 and C_Item.GetItemCount(19168)==1)
assert(GetLootSlotLink(1)==nil and GetLootSlotLink(2)~=nil)
clickSlot(2)
assert(GetNumLootItems()==0 and C_Item.GetItemCount(2840)==8)
"#;

#[test]
fn loot_claim_reaches_bag() {
    run_consumer(LOOT);
}

const MAIL: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearInbox()
A_Admin.SetMoney(500)
A_Admin.AddMail('Sender','First','Body',12345,{{item_id=19168,count=1},{item_id=2840,count=8}},12)
A_Admin.AddMail('Sender','Second','Body',9876,{},12)
A_Admin.OpenMailbox()
MailItem1Button:Click()
assert(OpenMailFrame:IsVisible())
OpenMailAttachmentButton1:Click()
assert(C_Item.GetItemCount(19168)==1)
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
fn inbox_claim_reaches_bag_and_balance() {
    run_consumer(MAIL);
}

const TRADE: &str = r#"
A_Admin.SetTarget('Audit Partner',20,8,false)
A_Admin.RequestTrade('Audit Partner')
assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click()
A_Admin.AddBagItem(0,5,19168,1)
A_Admin.AddBagItem(0,6,2840,8)
C_Container.PickupContainerItem(0,5)
TradePlayerItem1ItemButton:Click()
assert(TradePlayerItem1Name:GetText()==C_Item.GetItemNameByID(19168))
C_Container.PickupContainerItem(0,6)
TradePlayerItem2ItemButton:Click()
assert(TradePlayerItem2Name:GetText()==C_Item.GetItemNameByID(2840))
"#;

#[test]
fn trade_placement_refreshes_original_names() {
    run_consumer(TRADE);
}

const BANK: &str = r#"
A_Admin.ClearBags()
A_Admin.ClearGuildBank()
A_Admin.ClearGuildBankTabs()
A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,2,2,false)
A_Admin.AddGuildBankItem(1,1,19168,1)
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
assert(GetGuildBankItemLink(1,1)==nil and C_Item.GetItemCount(19168)==1)
withdraw(2)
assert(GetGuildBankItemLink(1,2)==nil and C_Item.GetItemCount(2840)==8)
assert(select(6,GetGuildBankTabInfo(1))==0)
"#;

#[test]
fn guild_bank_withdrawal_reaches_player_bags() {
    run_consumer(BANK);
}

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
fn class_and_form_change_original_power_bar() {
    run_consumer(POWER);
}

const BUYOUT: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.ClearInbox()
A_Admin.ClearAuctionBrowseResults()
A_Admin.ClearAuctionItemSearchResults()
A_Admin.SetMoney(500000)
A_Admin.AddAuctionBrowseResult(19168,29,2500,2,false,7001)
A_Admin.AddAuctionItemSearchResult(19168,29,101,1,1000,1100,2500,1,1800,'SellerOne')
A_Admin.AddAuctionItemSearchResult(19168,29,102,2,1200,1300,2700,2,3600,'SellerTwo')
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
clickRow(function(row) return row.itemKey and row.itemKey.itemID==19168 end)
local key=C_AuctionHouse.MakeItemKey(19168,29)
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
fn buyout_closes_confirmation_and_delivers_mail() {
    run_consumer(BUYOUT);
}

const BID: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.ClearInbox()
A_Admin.ClearAuctionBrowseResults()
A_Admin.ClearAuctionItemSearchResults()
A_Admin.ClearAuctionBids()
A_Admin.SetMoney(500000)
A_Admin.AddAuctionBrowseResult(item,level,buyout,quantity,false,7001)
A_Admin.AddAuctionItemSearchResult(item,level,101,quantity,1000,1100,buyout,band,seconds,'SellerOne')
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
clickRow(function(row) return row.itemKey and row.itemKey.itemID==item end)
clickRow(function(row) return row.auctionID==101 end)
local frame=AuctionHouseFrame.ItemBuyFrame.BidFrame
MoneyInputFrame_SetCopper(frame.BidAmount,bid)
assert(frame:IsVisible() and frame.BidButton:IsEnabled())
frame.BidButton:Click()
assert(StaticPopup_FindVisible('BID_AUCTION')):GetButton1():Click()
A_Admin.AdvanceTime(.6)
assert(GetMoney()==500000-bid and GetInboxNumItems()==0)
assert(C_AuctionHouse.GetNumItemSearchResults(C_AuctionHouse.MakeItemKey(item,level))==1)
assert(C_AuctionHouse.GetNumBids()==1)
local row=C_AuctionHouse.GetBidInfo(1)
assert(row.itemKey.itemID==item and row.itemKey.itemLevel==level, 'bid identity')
assert(row.quantity==quantity and row.timeLeftSeconds==seconds and row.timeLeft==band)
assert(row.bidAmount==bid and row.buyoutAmount==buyout and row.bidder==UnitGUID('player'))
assert(C_AuctionHouse.GetBidType(1).itemID==item)
local tab=AuctionHouseFrame.AuctionsTab or AuctionHouseFrame.Tab3
tab:Click()
A_Admin.AdvanceTime(.6)
assert(AuctionHouseFrameAuctionsFrameBidsTab):Click()
A_Admin.AdvanceTime(.6)
assert(AuctionHouseFrame.AuctionsFrame:IsDisplayingBids())
local f=EnumerateFrames()
local found=false
while f do
    if f:IsVisible() and f.rowData and f.rowData.auctionID==101 and f.Prefix and f.Icon and f.Text then
        assert(f.Text:GetText():find(C_Item.GetItemNameByID(item),1,true), 'name in original auction cell')
        assert(f.Icon:IsShown() and not f.Prefix:IsShown(), 'active bid must display icon without Sold prefix')
        found=true
    end
    f=EnumerateFrames(f)
end
assert(found,'visible original bid item cell')
"#;

#[test]
fn bid_confirmation_preserves_original_bid_item_display() {
    for (item, level, bid, buyout, quantity, band, seconds) in [
        (19168, 29, 1500, 2500, 1, 1, 1800),
        (2852, 6, 1800, 3200, 2, 2, 3600),
    ] {
        crate::common::with_timeout(120, move || {
            let env = game_env();
            env.exec(&format!("local item,level,bid,buyout,quantity,band,seconds={item},{level},{bid},{buyout},{quantity},{band},{seconds}\n{BID}")).unwrap();
        });
    }
}

const DESCRIPTION: &str = r#"
local function hover(spell, amount)
    A_Admin.SetActionSlot(1,spell)
    local f=ActionButton1
    assert(f:IsVisible())
    f:GetScript('OnEnter')(f,true)
    local found=false
    for i=1,GameTooltip:NumLines() do
        local text=_G['GameTooltipTextLeft'..i]:GetText() or ''
        if amount then assert(not text:find(amount..amount,1,true)) end
        if amount and text:find(amount,1,true) then found=true end
    end
    if amount then assert(found,'original action tooltip missing heal amount '..amount) end
    GameTooltip:Hide()
    return found
end
hover(19750, FLASH_AMOUNT)
-- R88h271 VERIFIED (70707): 82326 has no SpellEffect row; amount is omitted.
assert(not hover(82326,nil))
"#;

// The amounts of the rows with the spell power 100: 48 to 54 + 4.29 at level 60 on Forever, where a
// low rank has a tenth of the bonus, and 315.6 on Retail.
#[cfg(feature = "client-wowforever")]
const FLASH_AMOUNT: &str = "'52 to 59'";
#[cfg(feature = "client-retail")]
const FLASH_AMOUNT: &str = "'315'";

#[test]
fn action_tooltip_selects_one_healing_alternative() {
    crate::common::with_timeout(120, move || {
        let env = game_env();
        env.state().borrow_mut().player.stats.intellect = 100.0;
        env.exec(&DESCRIPTION.replace("FLASH_AMOUNT", FLASH_AMOUNT))
            .unwrap()
    });
}

const GUILD_SEARCH: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.ClearBags()
A_Admin.ClearGuildBank()
A_Admin.ClearGuildBankTabs()
A_Admin.AddBagItem(0,5,19168,1)
A_Admin.AddBagItem(0,6,2840,8)
A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
A_Admin.SetGuildBankRankPermissions(1,100000,{7,0,0,0,0,0},{20,0,0,0,0,0},false)
A_Admin.AddGuildBankItem(1,1,19168,1)
A_Admin.AddGuildBankItem(1,2,2840,8)
A_Admin.OpenGuildBank(); A_Admin.AdvanceTime(.4)
OpenBackpack(); A_Admin.AdvanceTime(.4)
local search = GuildItemSearchBox
assert(search:IsVisible())
local buttons = GuildBankFrame.Columns[1].Buttons
for _, case in ipairs({{'',true,true},{'Copper',false,true},{C_Item.GetItemNameByID(19168),true,false},{'',true,true}}) do
    search:SetFocus(); search:SetText(case[1])
    -- The first frame copies the text to the bag search box, the second one sends the event of that box.
    A_Admin.AdvanceTime(.2); A_Admin.AdvanceTime(.2)
    for slot=1,2 do
        local button, matches = buttons[slot], case[slot+1]
        assert(button:IsVisible() and button:GetID()==slot)
        assert(C_Container.GetContainerItemInfo(0,slot+4).isFiltered == not matches, 'bag control')
        assert(select(4,GetGuildBankItemInfo(1,slot)) == not matches, 'guild bank search flag: '..case[1])
        assert(button:GetMatchesSearch()==matches and button.ItemContextOverlay:IsShown()==not matches, 'original guild bank dimming')
    end
end
"#;

#[test]
fn guild_bank_search_dims_nonmatching_items() {
    run_consumer(GUILD_SEARCH);
}
