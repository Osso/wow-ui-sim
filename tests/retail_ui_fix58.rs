#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const UI: &str = r#"
    local startup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if startup then startup:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    local function tick(n)
        for i=1,n or 3 do A_Admin.AdvanceTime(.3) end
    end
    local function hover(frame)
        assert(frame:IsVisible(), 'hover target is hidden')
        GameTooltip:Hide()
        A_Admin.SetMouseOverFrame(frame)
        assert(frame:IsMouseOver())
        frame:GetScript('OnEnter')(frame, true)
    end
    local function tooltip_has(expected)
        if not GameTooltip:IsVisible() then return false end
        for i=1,GameTooltip:NumLines() do
            if _G['GameTooltipTextLeft'..i]:GetText() == expected then return true end
        end
        return false
    end
"#;

fn run_ui(env: &WowLuaEnv, scenario: &str) {
    env.exec(&format!("{UI}{scenario}")).unwrap();
}

prefork_full_ui_case! {
fn auction_repeated_confirmation_debits_once(env: &WowLuaEnv) {
    run_ui(env, AUCTION);
}
}

const AUCTION: &str = r#"
    local failures = {}
    local function accept(auctionID, bid)
        local popup = assert(StaticPopup_FindVisible('BID_AUCTION'))
        assert(popup.data.auctionID == auctionID and popup.data.bid == bid)
        assert(popup:GetButton1():IsEnabled())
        popup:GetButton1():Click(); tick()
    end
    local function matching_rows(auctionID, expected)
        local count, row = 0, nil
        local widget = EnumerateFrames()
        while widget do
            if widget:IsVisible() and widget:IsObjectType('Button') and type(widget.GetRowData) == 'function' then
                local data = widget:GetRowData()
                if data and data.auctionID == auctionID and (not expected or data.bidAmount == expected) then
                    count, row = count + 1, widget
                end
            end
            widget = EnumerateFrames(widget)
        end
        return count, row
    end
    for case, bid in ipairs({2100, 4200}) do
        local auctionID = 100 + case
        A_Admin.SetMoney(100000)
        A_Admin.ClearAuctionBids(); A_Admin.ClearAuctionBrowseResults(); A_Admin.ClearAuctionItemSearchResults()
        A_Admin.AddAuctionBrowseResult(1728,29,bid,1,false,7001)
        A_Admin.AddAuctionItemSearchResult(1728,29,auctionID,1,bid,bid-500,bid+2000,1,1800,'Seller')
        ShowAuctionHouseFrame(); AuctionHouseFrame.SearchBar.SearchButton:Click(); tick()
        local item = assert(C_AuctionHouse.GetBrowseResults()[1])
        AuctionHouseFrame.BrowseResultsFrame:OnBrowseResultSelected(item); tick()
        local _, row = matching_rows(auctionID)
        assert(row and row:GetScript('OnClick'), 'original listing not visible')
        row:Click('LeftButton'); tick()
        local button = AuctionHouseFrame.ItemBuyFrame.BidFrame.BidButton
        assert(button:IsVisible() and button:IsEnabled()); button:Click(); tick()
        accept(auctionID, bid)
        assert(GetMoney() == 100000-bid and C_AuctionHouse.GetNumBids() == 1, 'first bid did not settle')
        local listing = C_AuctionHouse.GetItemSearchResultInfo(item.itemKey, 1)
        local high = listing.bidder == UnitGUID('player') and listing.bidAmount == bid and not button:IsEnabled()

        -- Replay the stale confirmation through Blizzard's original prompt and Accept handler.
        AuctionHouseFrame:StartItemBid(auctionID, bid); tick(); accept(auctionID, bid)
        AuctionHouseFrame.AuctionsTab:Click(); tick()
        local auctions = AuctionHouseFrame.AuctionsFrame
        assert(auctions.BidsTab:IsVisible()); auctions.BidsTab:Click(); tick()
        assert(auctions.BidsList:IsVisible())
        local rows = matching_rows(auctionID, bid)
        local balance, bids = GetMoney(), C_AuctionHouse.GetNumBids()
        if not high or balance ~= 100000-bid or bids ~= 1 or rows ~= 1 then
            failures[#failures+1] = ('bid %d: high=%s balance=%d bids=%d rows=%d'):format(bid,tostring(high),balance,bids,rows)
        end
        HideUIPanel(AuctionHouseFrame); tick()
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn mail_cancel_returns_items_without_sending_them(env: &WowLuaEnv) {
    run_ui(env, MAIL);
}
}

const MAIL: &str = r#"
    local failures = {}
    for _, case in ipairs({{2840,5},{1728,1}}) do
        local id, count = unpack(case)
        A_Admin.ClearBags(); A_Admin.ClearInbox(); A_Admin.SetMoney(100000)
        A_Admin.AddBagItem(0,2,id,count)
        A_Admin.OpenMailbox(); tick(); MailFrameTab2:Click(); tick()
        assert(SendMailFrame:IsVisible())
        SendMailNameEditBox:SetText('Firstrecipient'); SendMailSubjectEditBox:SetText('Draft to cancel')
        C_Container.PickupContainerItem(0,2)
        SendMailFrame.SendMailAttachments[1]:Click('LeftButton'); tick()
        assert(HasSendMailItem(1) and not CursorHasItem())
        MailFrameTab1:Click(); tick(); MailFrameTab2:Click(); tick()
        assert(HasSendMailItem(1), 'a tab switch is not a cancellation')
        assert(SendMailCancelButton:IsVisible() and SendMailCancelButton:IsEnabled())
        SendMailCancelButton:Click(); tick()
        assert(not MailFrame:IsVisible(), 'Cancel did not close the mailbox')
        local inbox, owned = GetInboxNumItems(), C_Item.GetItemCount(id)
        local source = C_Container.GetContainerItemInfo(0, 2)
        A_Admin.OpenMailbox(); tick()
        if not SendMailFrame:IsVisible() then MailFrameTab2:Click(); tick() end
        local stale = HasSendMailItem(1)
        assert(SendMailNameEditBox:GetText() == '')
        SendMailNameEditBox:SetText('Secondrecipient'); SendMailSubjectEditBox:SetText('New text-only message')
        SendMailBodyEditBox:SetText('No attachment'); tick()
        assert(SendMailMailButton:IsEnabled()); SendMailMailButton:Click('LeftButton'); tick()
        assert(GetInboxNumItems() == 1 and select(4,GetInboxHeaderInfo(1)) == 'New text-only message')
        local _, received = GetInboxItem(1,1)
        local released = source and source.itemID == id and source.stackCount == count and not source.isLocked
        if inbox ~= 0 or owned ~= count or not released or stale or received or C_Item.GetItemCount(id) ~= count then
            failures[#failures+1] = ('item %d: inbox=%d owned=%d stale=%s delivered=%s'):format(id,inbox,owned,tostring(stale),tostring(received))
        end
        HideUIPanel(MailFrame); tick()
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn item_upgrade_hover_tracks_selected_copy(env: &WowLuaEnv) {
    run_ui(env, UPGRADE);
}
}

const UPGRADE: &str = r#"
    local failures = {}
    for _, id in ipairs({1728,221125}) do
        A_Admin.ClearBags(); A_Admin.SetItemLocationInputs(16,false,{})
        A_Admin.AddBagItem(0,2,id,1); A_Admin.AddBagItem(0,3,id,1)
        local loc = ItemLocation:CreateFromBagAndSlot(0,2)
        local name, _, _, level = C_Item.GetItemInfo(id)
        local icon = assert(C_Item.GetItemIconByID(id))
        local upgraded = level + 4
        A_Admin.SetItemUpgradeEligibility(loc,true)
        A_Admin.SetItemUpgradePreview(id,string.format([=[{"currentItemLevel":%d,"isPvpItemLevel":false,"info":{"iconID":%d,"name":"%s","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":%d,"maxItemLevel":%d,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":4,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]=],level,icon,name,level,upgraded))
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemUpgrade)
        local panel = ItemUpgradeFrame; tick()
        assert(panel:IsVisible()); panel.UpgradeItemButton:Click('LeftButton'); tick()
        assert(EquipmentFlyoutFrame:IsVisible())
        local choice
        for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
            if button:IsVisible() then
                local item = button:GetItemLocation()
                if item and item.bagID == 0 and item.slotIndex == 2 then choice = button; break end
            end
        end
        assert(choice and choice:IsEnabled()); choice:Click('LeftButton'); tick()
        assert(panel.UpgradeButton:IsEnabled())
        assert(C_ItemUpgrade.GetItemHyperlink() == C_Item.GetItemLink(loc))
        hover(panel.UpgradeItemButton)
        assert(tooltip_has(name) and tooltip_has(ITEM_LEVEL:format(level)), 'initial hover does not match selected item')
        GameTooltip:Hide(); panel.UpgradeButton:Click(); tick()
        assert(StaticPopup_FindVisible('CONFIRM_UPGRADE_ITEM')):GetButton1():Click(); tick(9)
        assert(not panel.UpgradeButton:IsEnabled() and C_ItemUpgrade.GetItemUpgradeCurrentLevel() == upgraded)
        local progress = ITEM_UPGRADE_PROGRESS_LEVEL_FORMAT:format(2,2,upgraded,level,upgraded)
        assert(panel.ItemInfo.UpgradeProgress:GetText() == progress, 'panel did not draw the new level')
        hover(panel.UpgradeItemButton)
        if not tooltip_has(name) or not tooltip_has(ITEM_LEVEL:format(upgraded)) then
            failures[#failures+1] = ('item %d hover: expected %d, got %s'):format(id,upgraded,tostring(GameTooltipTextLeft2:GetText()))
        end
        local other = C_TooltipInfo.GetBagItem(0,3)
        assert(other.lines[2].leftText == ITEM_LEVEL:format(level), 'upgrade changed another owned copy')
        GameTooltip:Hide(); HideUIPanel(panel); tick()
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn possess_hover_tracks_slot_startup_and_transitions(env: &WowLuaEnv) {
    run_ui(env, POSSESS);
}
}

const POSSESS: &str = r#"
    local paths = {
        [116] = [[Interface\Icons\Spell_Frost_FrostBolt02]],
        [133] = [[Interface\Icons\Spell_Fire_FlameBolt]],
    }
    local failures = {}
    local function check(spell, label)
        local button = PossessButton1
        local _, id, enabled = GetPossessInfo(1)
        local expectedIcon = C_Spell.GetSpellInfo(spell).iconID
        assert(id == spell and enabled and button.icon:GetTexture() == expectedIcon, 'Possess icon must match the slot')
        hover(button)
        if not tooltip_has(C_Spell.GetSpellName(spell)) then
            failures[#failures+1] = label..' '..spell..': '..tostring(GameTooltipTextLeft1:GetText())
        end
    end
    local function publish(spell)
        A_Admin.SetPossessActionSlot(1,paths[spell],spell,true)
        A_Admin.SetPossessBarVisible(true); A_Admin.FireEvent('UPDATE_POSSESS_BAR'); tick()
    end
    for _, first in ipairs({116,133}) do
        A_Admin.SetPossessionSpellID(0)
        publish(first); check(first, 'startup')
        A_Admin.SetPossessionSpellID(first)
        local nextSpell = first == 116 and 133 or 116
        publish(nextSpell); check(nextSpell, 'transition')
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn death_recap_draws_only_decodable_events(env: &WowLuaEnv) {
    run_ui(env, RECAP);
}
}

const RECAP: &str = r#"
    local failures = {}
    for _, hp in ipairs({24,63}) do
        local id = 1000 + hp
        A_Admin.ClearDeathRecaps(); A_Admin.AddDeathRecap(id,true,100,hp)
        OpenDeathRecapUI(id); tick()
        local panel = DeathRecapFrame
        assert(panel:IsVisible())
        if panel:GetEntryFrameCount() ~= 0 or not panel:GetUnavailableFontString():IsVisible() then
            failures[#failures+1] = ('health-only observation at %d HP drew an event row'):format(hp)
        end
        HideUIPanel(panel)
        A_Admin.ClearDeathRecaps(); A_Admin.AddDeathRecap(id,true,100,hp,100-hp)
        OpenDeathRecapUI(id); tick()
        assert(panel:GetEntryFrameCount() == 1 and not panel:GetUnavailableFontString():IsShown())
        local row = panel.ScrollBox:GetFrames()[1]
        assert(row:GetHealthPercent() == hp and row.SpellInfo.Name:GetText():find(ACTION_SWING,1,true))
        hover(row.DamageInfo)
        assert(tooltip_has(DEATH_RECAP_DEATH_TT:format(hp)), 'missing health from original damage hover')
        GameTooltip:Hide(); HideUIPanel(panel)
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

const AUCTION_UI: &str = include_str!("fixtures/ui_fix_78/helpers.lua");

prefork_full_ui_case! {
fn auction_listing_hover_preserves_supplied_level(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_78/hover.lua")));
}
}

prefork_full_ui_case! {
fn auction_sell_compares_actual_result_levels(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_78/sell.lua")));
}
}

prefork_full_ui_case! {
fn auction_browse_equipment_names_display_level(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_78/browse.lua")));
}
}

prefork_full_ui_case! {
fn auction_bid_only_buyout_cell_remains_hidden(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_78/buyout.lua")));
}
}

prefork_full_ui_case! {
fn auction_79_owner(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_79/owner.lua")));
}
}

prefork_full_ui_case! {
fn auction_79_quantity(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_79/quantity.lua")));
}
}

prefork_full_ui_case! {
fn auction_79_sort(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_79/sort.lua")));
}
}

prefork_full_ui_case! {
fn auction_79_level(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_79/level.lua")));
}
}

prefork_full_ui_case! {
fn auction_79_filter(env: &WowLuaEnv) {
    run_ui(env, &format!("{AUCTION_UI}{}", include_str!("fixtures/ui_fix_79/filter.lua")));
}
}
