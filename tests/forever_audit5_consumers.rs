#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

#[test]
fn gossip_rows_open_quest_details_for_distinct_offers() {
    startup().exec(GOSSIP_OFFERS).unwrap();
}

const GOSSIP_OFFERS: &str = r#"
    local function find(frame, questID)
        if frame:GetObjectType() == 'Button' and frame:GetID() == questID
            and frame:IsVisible() and frame.OnClick then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local row = find(child, questID)
            if row then return row end
        end
    end
    for _, offer in ipairs({{80002, 'Supply Run'}, {81142, 'Collect the records'}}) do
        A_Admin.OpenQuestNpc(offer[1], offer[2])
        assert(not QuestFrame:IsVisible())
        assert(find(GossipFrame, offer[1]), 'original available quest row'):Click()
        assert(QuestFrameDetailPanel:IsVisible(), 'selected offer must open quest details')
        assert(QuestInfoTitleHeader:GetText() == offer[2], 'details must show the selected title')
        HideUIPanel(QuestFrame)
    end
    A_Admin.SetQuestOfferClassification(81143, '{"fromAdventureMap":true}')
    A_Admin.OpenQuestNpc(81143,'Map assignment')
    assert(find(GossipFrame, 81143), 'original map-assigned quest row'):Click()
    assert(not QuestFrameDetailPanel:IsVisible(), 'map offers use the alternate path')
"#;

#[test]
fn reward_panel_shows_supplied_item_rows() {
    startup().exec(QUEST_REWARDS).unwrap();
}

const QUEST_REWARDS: &str = r#"
    A_Admin.OpenMultiQuestNpc()
    A_Admin.SetQuestLogRewardItems(80001, {
        {name='Copper Bar', texture='Interface\\Icons\\INV_Ingot_02', count=8, quality=1, isUsable=true, itemID=2840},
        {name='Hearthstone', texture='Interface\\Icons\\INV_Misc_Rune_01', count=2, quality=1, isUsable=true, itemID=6948},
    })
    SelectActiveQuest(1)
    assert(QuestFrameRewardPanel:IsVisible())
    local rewards = QuestInfoFrame.rewardsFrame.RewardButtons
    assert(rewards[1]:IsVisible() and rewards[1].Name:GetText() == 'Copper Bar')
    assert(rewards[2]:IsVisible() and rewards[2].Name:GetText() == 'Hearthstone')
"#;

#[test]
fn inspect_level_line_tracks_successive_target_levels() {
    startup()
        .exec(
            r#"
            for _, target in ipairs({{'Jaina',18,8}, {'Uther',43,2}}) do
                A_Admin.SetTarget(target[1],target[2],target[3],false)
                InspectUnit('target')
                A_Admin.FireEvent('INSPECT_READY',UnitGUID('target'))
                assert(InspectLevelText:IsVisible())
                assert(InspectLevelText:GetText():find(tostring(target[2]),1,true), 'inspect level line')
                HideUIPanel(InspectFrame)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn direct_trade_title_shows_each_targets_name() {
    startup()
        .exec(
            r#"
            for _, name in ipairs({'Audit Trader', 'Second Trader'}) do
                A_Admin.SetTarget(name,20,1,false)
                InitiateTrade('target')
                A_Admin.FireEvent('TRADE_SHOW')
                assert(TradeFrame:IsVisible())
                assert(TradeFrameRecipientNameText:GetText() == name, 'trade recipient name')
                TradeFrameCancelButton:Click()
                A_Admin.FireEvent('TRADE_CLOSED')
            end
            "#,
        )
        .unwrap();
}

#[test]
fn gamepad_action_bar_follows_both_admin_input_transitions() {
    startup()
        .exec(
            r#"
            A_Admin.SetManualClock(100)
            C_CVar.SetCVar('GamePadEnable','1')
            A_Admin.SetUsingGamepad(false)
            assert(MainActionBar:IsVisible() and not GamepadMainActionBarFrame:IsVisible())
            A_Admin.SetUsingGamepad(true)
            A_Admin.AdvanceTime(.25)
            assert(GamepadMainActionBarFrame:IsVisible() and not MainActionBar:IsVisible())
            A_Admin.SetUsingGamepad(false)
            A_Admin.AdvanceTime(.25)
            assert(MainActionBar:IsVisible() and not GamepadMainActionBarFrame:IsVisible())
            "#,
        )
        .unwrap();
}

#[test]
fn auction_sell_accepts_items_dragged_from_distinct_bag_slots() {
    startup().exec(SELL_DRAGS).unwrap();
}

const SELL_DRAGS: &str = r#"
    A_Admin.AddBagItem(0,1,1728,1)
    A_Admin.AddBagItem(0,2,2840,8)
    ShowAuctionHouseFrame()
    AuctionHouseFrameSellTab:Click()
    local sell = AuctionHouseFrame.ItemSellFrame
    local drag = assert(sell.Overlay:GetScript('OnReceiveDrag'), 'original sell basket drag script')
    for slot, item in ipairs({1728,2840}) do
        C_Container.PickupContainerItem(0,slot)
        drag(sell.Overlay)
        local current = assert(AuctionHouseFrame.ItemSellFrame:GetItem(), 'the sell pane takes the bag item')
        assert(C_Item.GetItemID(current) == item)
        assert(C_Container.GetContainerItemID(0,slot) == item, 'sell reserve does not remove item')
        ClearCursor()
    end
"#;

#[test]
fn recap_button_opens_a_damage_entry_for_each_recap() {
    startup().exec(RECAP_ROWS).unwrap();
}

const RECAP_ROWS: &str = r#"
    A_Admin.SetPlayerHealth(0,100)
    A_Admin.SetReleaseTimeRemaining(90)
    for sequence, damage in ipairs({75,96}) do
        A_Admin.AddDeathRecap(100+sequence,true,100,5,damage)
        A_Admin.FireEvent('PLAYER_DEAD')
        local popup = assert(StaticPopup_FindVisible('DEATH'))
        popup:GetButton4():Click()
        assert(DeathRecapFrame:IsVisible())
        local rows = DeathRecapFrame.ScrollBox:GetFrames()
        assert(#rows == 1 and rows[1]:IsVisible(), 'recap has one visible event')
        assert(rows[1]:GetElementData().amount == damage)
        HideUIPanel(DeathRecapFrame)
    end
"#;

#[test]
fn original_price_header_sorts_both_directions() {
    startup().exec(AUCTION_PRICE).unwrap();
}

const AUCTION_PRICE: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearAuctionBrowseResults()
    A_Admin.AddAuctionBrowseResult(6948,1,2500,4,false,7001)
    A_Admin.AddAuctionBrowseResult(1728,1,9000000,1,true,7002)
    A_Admin.AddAuctionBrowseResult(2840,1,12500,12,false,7003)
    ShowAuctionHouseFrame()
    AuctionHouseFrame.SearchBar.SearchButton:Click()
    A_Admin.AdvanceTime(.1)
    local function find(frame)
        if frame.sortOrder == Enum.AuctionHouseSortOrder.Price and frame.Click and frame:IsVisible() then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local found = find(child)
            if found then return found end
        end
    end
    local header = assert(find(AuctionHouseFrame), 'original price header')
    local function order()
        local results = C_AuctionHouse.GetBrowseResults()
        return results[1].minPrice, results[2].minPrice, results[3].minPrice
    end
    header:Click()
    A_Admin.AdvanceTime(.1)
    local first, middle, last = order()
    assert(middle == 12500 and first ~= last, 'price header sorts all three results')
    header:Click()
    A_Admin.AdvanceTime(.1)
    local newFirst, newMiddle, newLast = order()
    assert(newFirst == last and newMiddle == middle and newLast == first, 'price reverses')
"#;

#[test]
fn original_swing_timer_updates_for_distinct_swing_durations() {
    startup().exec(SWING_TIMER).unwrap();
}

const SWING_TIMER: &str = r#"
    A_Admin.SetManualClock(50)
    C_CVar.SetCVar('showSwingTimer','1')
    A_Admin.SetInCombat(true)
    A_Admin.FireEvent('PLAYER_IN_COMBAT_CHANGED')
    assert(SwingTimerManagerFrame:IsEventRegistered('PLAYER_SWING'))
    local bar = SwingTimerMainHandFrame.StatusBar
    for _, seconds in ipairs({3,5}) do
        A_Admin.FireEvent('PLAYER_SWING',seconds,Enum.PlayerSwingType.MainHand)
        A_Admin.AdvanceTime(.5)
        assert(SwingTimerMainHandFrame:IsVisible())
        assert(math.abs(bar:GetValue() - .5 / seconds) < .001)
    end
"#;

#[test]
fn pet_journal_summon_button_toggles_an_owned_pet() {
    startup().exec(PET_SUMMON).unwrap();
}

const PET_SUMMON: &str = r#"
    A_Admin.SetPetCollected(39,true)
    ToggleCollectionsJournal(2)
    local guid, species, owned = C_PetJournal.GetPetInfoByIndex(1)
    assert(owned and species == 39)
    local button = PetJournal.SummonButton
    assert(button:IsEnabled() and button:GetText() == SUMMON)
    button:Click()
    assert(C_PetJournal.GetSummonedPetGUID() == guid)
    assert(button:GetText() == DISMISS)
    button:Click()
    assert(C_PetJournal.GetSummonedPetGUID() == nil)
    assert(button:GetText() == SUMMON)
"#;

#[test]
fn favorites_search_tracks_the_stars_clicked_in_original_rows() {
    startup().exec(AUCTION_FAVORITES).unwrap();
}

const AUCTION_FAVORITES: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearAuctionBrowseResults()
    A_Admin.AddAuctionBrowseResult(6948,1,2500,4,false,7001)
    A_Admin.AddAuctionBrowseResult(2840,1,12500,12,false,7003)
    ShowAuctionHouseFrame()
    local search = AuctionHouseFrame.SearchBar.SearchButton
    local favorites = AuctionHouseFrame.SearchBar.FavoritesSearchButton
    local function find(frame, item)
        if frame.itemKey and frame.itemKey.itemID == item and frame.IsFavorite and frame:IsVisible() then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local found = find(child, item)
            if found then return found end
        end
    end
    for _, item in ipairs({6948,2840}) do
        search:Click()
        A_Admin.AdvanceTime(.1)
        local star = assert(find(AuctionHouseFrame, item), 'original auction favorite star')
        assert(not star:IsFavorite() and not favorites:IsEnabled())
        star:Click()
        assert(star:IsFavorite() and favorites:IsEnabled())
        favorites:Click()
        A_Admin.AdvanceTime(.1)
        local results = C_AuctionHouse.GetBrowseResults()
        assert(#results == 1 and results[1].itemKey.itemID == item)
        assert(find(AuctionHouseFrame, item), 'favorite row remains visible'):Click()
        assert(not favorites:IsEnabled())
    end
"#;

#[test]
fn original_browse_rows_choose_one_role_display_and_named_leader() {
    startup().exec(LFG_ROWS).unwrap();
}

#[test]
fn gamepad_spellbook_positions_the_original_cursor_at_the_selected_entry() {
    startup().exec(GAMEPAD_SPELLBOOK).unwrap();
}

const GAMEPAD_SPELLBOOK: &str = r#"
    C_CVar.SetCVar('GamePadEnable','1')
    A_Admin.SetUsingGamepad(true)
    ToggleSpellBook()
    assert(PlayerSpellsFrame:IsVisible())
    local selected = assert(SmartNavigation.currentButton, 'spellbook selects a button')
    assert(selected:IsVisible() and selected:GetParent().spellBookItemInfo)
    local _, anchor = SmartNavigation:GetPoint(1)
    assert(anchor == selected, 'cursor is positioned on the spell entry')
    ToggleSpellBook()
    assert(not PlayerSpellsFrame:IsVisible())
    assert(SmartNavigation.currentButton ~= selected, 'closed book does not retain selection')
"#;

#[test]
fn guild_bank_uses_an_additive_overlay_for_both_checked_tabs() {
    startup().exec(GUILD_BANK_TABS).unwrap();
}

const GUILD_BANK_TABS: &str = r#"
    A_Admin.SetGuildInfo('Vault Keepers','Banker',12)
    A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
    A_Admin.AddGuildBankTab('Supplies','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false)
    A_Admin.OpenGuildBank()
    for tab, frame in ipairs({GuildBankTab1,GuildBankTab2}) do
        frame.Button:Click()
        assert(GetCurrentGuildBankTab() == tab and frame.Button:GetChecked())
        local overlay = frame.Button:GetCheckedTexture()
        assert(overlay:IsVisible() and overlay:GetBlendMode() == 'ADD', 'selection adds light to the icon')
    end
"#;

const LFG_ROWS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearPremadeListings()
    local function listing(name, role, otherRole)
        local id = A_Admin.AddPremadeListing('Audit Deadmines','Looking for members',799,2,5)
        A_Admin.SetPremadeListingMembers(id,{
            {name=name,level=20,className='Warrior',classFilename='WARRIOR',assignedRole=role,lfgRoles={tank=true,healer=false,dps=true},isLeader=true},
            {name='Selwyn',level=19,className='Priest',classFilename='PRIEST',assignedRole=otherRole,lfgRoles={tank=false,healer=true,dps=false},isLeader=false},
        })
        return id
    end
    local first = listing('Brakka','TANK','HEALER')
    local second = listing('Edda','DAMAGER','HEALER')
    ToggleGroupFinderFrame()
    LFGVanilla_ShowFrame(2)
    LFGBrowseFrame.CategoryDropdown:SetValue(2)
    LFGBrowseCategoryButton_OnClick()
    A_Admin.AdvanceTime(.2)
    local function find(frame, id)
        if frame.resultID == id and frame:IsVisible() and frame.Name and frame.ActivityName then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local found = find(child, id)
            if found then return found end
        end
    end
    for _, check in ipairs({{first,'Brakka',1,0},{second,'Edda',0,1}}) do
        local row = assert(find(LFGBrowseFrame, check[1]), 'original LFG browse row')
        assert(row.Name:GetText() == check[2], 'row displays the supplied leader')
        local info = C_LFGList.GetSearchResultMemberCounts(check[1])
        assert(info.TANK == check[3] and info.HEALER == 1 and info.DAMAGER == check[4])
        local panel = row.DataDisplay
        local visible = 0
        for _, control in ipairs({panel.Solo,panel.RoleCount,panel.Enumerate,panel.PlayerCount,panel.Comment}) do
            if control:IsVisible() then visible = visible + 1 end
        end
        assert(visible == 1, 'role displays must not overlap')
    end
"#;
