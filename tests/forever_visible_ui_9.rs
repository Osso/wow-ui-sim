#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    let env = replay_env();
    env.exec(&format!("{SETUP}{script}")).unwrap();
}

fn replay_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

const SETUP: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    local function tick(n) A_Admin.AdvanceTime(n or .4) end
    local function stack(bag, slot, id, count)
        local info = C_Container.GetContainerItemInfo(bag, slot)
        assert(info and info.itemID == id and info.stackCount == count,
            ('expected %s x %s in %s:%s'):format(id, count, bag, slot))
    end
    local function bagButton(bag, slot)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f.GetItemLocation and f.GetBagID
                and f:GetBagID() == bag and f:GetID() == slot then return f end
            f = EnumerateFrames(f)
        end
        error('missing bag button for slot '..slot)
    end
"#;

#[test]
fn original_merchant_buys_two_offers() {
    replay(BUY_OFFERS);
}

const BUY_OFFERS: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(500000)
    A_Admin.SetMerchantItems({159,2840})
    A_Admin.SetMerchantOfferCost(1,25,{},{})
    A_Admin.SetMerchantOfferCost(2,73,{},{})
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Merchant)
    OpenBackpack(); tick()
    for i, offer in ipairs({{159,25},{2840,73}}) do
        local button = _G['MerchantItem'..i..'ItemButton']
        assert(button:IsVisible() and button:IsEnabled())
        local before = GetMoney()
        button:Click('RightButton'); tick()
        stack(0,i,offer[1],1)
        assert(GetMoney() == before-offer[2])
    end
"#;

#[test]
fn original_merchant_buys_back_two_stacks() {
    replay(BUYBACK);
}

const BUYBACK: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(500000)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Merchant)
    A_Admin.AddBuybackItem(2840,8,240,true,false)
    A_Admin.AddBuybackItem(2835,13,130,true,false)
    MerchantFrameTab2:Click(); tick()
    for i, entry in ipairs({{2840,8,240},{2835,13,130}}) do
        local button = MerchantItem1ItemButton
        assert(button:IsVisible() and button:IsEnabled())
        local before = GetMoney()
        button:Click(); tick()
        stack(0,i,entry[1],entry[2])
        assert(GetMoney() == before-entry[3] and GetNumBuybackItems() == 2-i)
    end
"#;

#[test]
fn original_bank_moves_two_stacks_both_ways() {
    replay(BANK);
}

const BANK: &str = r#"
    local character, bag = Enum.BankType.Character, Enum.BagIndex.CharacterBankTab_1
    A_Admin.ClearBags()
    A_Admin.SetBankViewableTypes({character})
    A_Admin.SetPurchasedBankTabData(character, {{ID=bag,name='Character',icon=134400,depositFlags=0,
        tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(character,'{"maximumTabs":3}')
    A_Admin.AddBagItem(bag,2,19168,1)
    A_Admin.AddBagItem(bag,3,2840,8)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
    OpenBackpack(); tick()
    assert(BankFrame:IsVisible() and BankFrame:GetActiveBankType() == character)
    for i, item in ipairs({{19168,1},{2840,8}}) do
        local button = assert(BankFrame.BankPanel:FindItemButtonByBankTabAndContainerSlotID(bag,i+1))
        assert(button:IsVisible())
        button:Click('RightButton'); tick()
        stack(0,i,item[1],item[2])
        assert(not C_Container.GetContainerItemID(bag,i+1))
    end
    for i, item in ipairs({{19168,1},{2840,8}}) do
        bagButton(0,i):Click('RightButton'); tick()
        stack(bag,i,item[1],item[2])
        assert(not C_Container.GetContainerItemID(0,i))
    end
"#;

#[test]
fn original_edit_mode_save_activates_two_layouts() {
    replay(EDIT_MODE);
}

const EDIT_MODE: &str = r#"
    local function menuRow(text)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f:IsObjectType('Button') then
                for _, r in ipairs({f:GetRegions()}) do
                    if r:IsObjectType('FontString') and r:GetText() == text then return f end
                end
                if f:GetText() == text then return f end
            end
            f = EnumerateFrames(f)
        end
    end
    ShowUIPanel(EditModeManagerFrame)
    local frame, dialog = EditModeManagerFrame, EditModeLayoutDialog
    for _, name in ipairs({'Audit Raid Layout', 'Audit Dungeon Layout'}) do
        local before = C_EditMode.GetLayouts()
        frame.LayoutDropdown:OpenMenu(); tick()
        assert(menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false))):Click('LeftButton')
        assert(dialog:IsVisible())
        dialog.LayoutNameEditBox:SetText(name); tick()
        assert(dialog.AcceptButton:IsEnabled())
        dialog.AcceptButton:Click(); tick()
        local saved = C_EditMode.GetLayouts()
        assert(saved.activeLayout ~= before.activeLayout and #saved.layouts == #before.layouts + 1)
        assert(frame.LayoutDropdown:GetText() == name and not dialog:IsVisible())
    end
"#;

const HOVER: &str = r#"
    local function hover(id)
        GameTooltip:Hide()
        A_Admin.SetActionSlot(1,id)
        local button = ActionButton1
        assert(button:IsVisible() and select(2,GetActionInfo(1)) == id)
        A_Admin.SetMousePosition(button:GetCenter())
        assert(button:GetScript('OnEnter'))(button,true)
        assert(GameTooltip:IsVisible())
        local lines = {}
        for i=1,GameTooltip:NumLines() do
            lines[i] = _G['GameTooltipTextLeft'..i]:GetText() or ''
        end
        return lines[1], table.concat(lines,'\n')
    end
"#;

#[test]
fn original_action_hover_reads_seven_starter_spells() {
    replay(&format!("{HOVER}{STARTER_SPELLS}"));
}

const STARTER_SPELLS: &str = r#"
    for _, row in ipairs({{78,'Heroic Strike','amount of threat'},{585,'Smite','Holy damage'},
        {1752,'Sinister Strike','combo point'},{331,'Healing Wave','friendly target'},
        {686,'Shadow Bolt','Shadow damage'},{5176,'Wrath','Nature damage'},
        {75,'Auto Shot','until cancelled'}}) do
        local title, text = hover(row[1])
        assert(title == row[2] and text:find(row[3],1,true), ('wrong tooltip for %d: %s'):format(row[1],text))
    end
"#;

#[test]
fn original_hud_removes_auras_at_two_deadlines() {
    replay(AURA_EXPIRY);
}

const AURA_EXPIRY: &str = r#"
    local function visibleAura(frame, id)
        for _, button in ipairs({frame.AuraContainer:GetChildren()}) do
            if button:IsVisible() and button.buttonInfo and button.buttonInfo.auraInstanceID == id then return true end
        end
        return false
    end
    A_Admin.ClearBuffs()
    A_Admin.AddBuff(1459,'Arcane Intellect',135932,20,1,'player')
    A_Admin.AddDebuff(1714,'Curse of Tongues',136139,7,2,'Curse')
    local buff = C_UnitAuras.GetAuraDataByIndex('player',1,'HELPFUL').auraInstanceID
    local debuff = C_UnitAuras.GetAuraDataByIndex('player',1,'HARMFUL').auraInstanceID
    tick(6)
    assert(visibleAura(BuffFrame,buff) and visibleAura(DebuffFrame,debuff), 'timed auras missing before expiry')
    tick(1)
    assert(not visibleAura(DebuffFrame,debuff) and visibleAura(BuffFrame,buff), 'first aura deadline did not update the HUD')
    tick(13)
    assert(not visibleAura(BuffFrame,buff), 'second aura deadline did not update the HUD')
"#;

#[test]
fn original_quest_details_checks_share_flag_and_party() {
    replay(QUEST_SHARE);
}

const QUEST_SHARE: &str = r#"
    A_Admin.SetQuestLogEntry(88001,'Audit: Gather Supplies',false)
    A_Admin.SetQuestLogEntry(88002,'Audit: Signal the Watch',false)
    A_Admin.SetQuestShareFlags(88001,8)
    A_Admin.SetQuestShareFlags(88002,0)
    C_QuestLog.AddQuestWatch(88001)
    C_QuestLog.AddQuestWatch(88002)
    A_Admin.FireEvent('QUEST_LOG_UPDATE'); tick()
    ToggleQuestLog()
    local detail = QuestMapFrame.DetailsFrame
    local function selectQuest(id)
        local row = assert(QuestLogQuests_GetQuestButton(id))
        assert(row:IsVisible())
        assert(row:GetScript('OnClick'))(row,'LeftButton')
        assert(detail:IsVisible() and detail.questID == id, 'wrong displayed quest: '..id)
    end
    for _, grouped in ipairs({false,true}) do
        A_Admin.SetPartySize(grouped and 1 or 0)
        if grouped then A_Admin.SetPartyMember(1,'Audit Partner',1,30) end
        selectQuest(88001)
        assert(detail.ShareButton:IsEnabled() == grouped, 'share did not follow party membership')
        if grouped then
            detail.ShareButton:Click(); tick()
            assert(A_Admin.GetLastQuestShareRequest() == 88001, 'wrong selected quest was submitted')
        end
        detail.BackFrame.BackButton:Click(); tick()
        selectQuest(88002)
        assert(not detail.ShareButton:IsEnabled(), 'quest without share flag is pushable')
        detail.BackFrame.BackButton:Click(); tick()
    end
"#;

#[test]
fn original_add_friend_continue_is_on_screen() {
    replay(ADD_FRIEND);
}

const ADD_FRIEND: &str = r#"
    ToggleFriendsPanel(); tick()
    assert(FriendsFrameAddFriendButton:IsVisible())
    for _, realID in ipairs({false,true}) do
        SetCVar('addFriendInfoShown',0)
        A_Admin.SetPlayerBattleNetInfo('Audit#1234',12,nil,false,false,realID,false,true)
        FriendsFrameAddFriendButton:Click(); tick()
        local info = AddFriendInfoFrame
        local title = info.InfoContainer.LeftTextContainer.Title
        assert(title:GetText() == (realID and BATTLETAG_OR_REAL_ID_LABEL or BATTLETAG_LABEL))
        local okay = info.OkayButton
        assert(okay:IsVisible() and okay:GetBottom() >= 0 and okay:GetTop() <= UIParent:GetHeight(), 'Continue is off screen')
        okay:Click(); tick()
        assert(AddFriendNameEditBox:IsVisible() and not info:IsVisible())
        AddFriendNameEditBox:SetText('example@example.com'); tick()
        assert(AddFriendEntryFrameAcceptButton:IsEnabled() == realID)
        AddFriendNameEditBox:SetText('Audit#3210'); tick()
        assert(AddFriendEntryFrameAcceptButton:IsEnabled())
        AddFriendFrame.CloseButton:Click(); tick()
    end
"#;

#[test]
fn original_bare_who_uses_current_area() {
    replay(BARE_WHO);
}

const BARE_WHO: &str = r#"
    for _, row in ipairs({{'Stormwind City',84},{'Duskwood',47}}) do
        A_Admin.SetZone(row[1],row[2])
        ChatFrameUtil.OpenChat('/who')
        local edit = ChatFrameUtil.ChooseBoxForSend()
        edit:SetText('/who')
        assert(edit:GetScript('OnEnterPressed'))(edit)
        tick()
        assert(LFGWhoListFrame:IsVisible(), 'bare /who did not show the Who List')
        assert(WhoFrameEditBox:GetText():find('"'..row[1]..'"',1,true), 'wrong area in default query')
        ToggleGroupFinderFrame(); tick()
        assert(not LFGParentFrame:IsShown(), 'group finder did not close before the next replay')
    end
"#;

#[test]
fn original_who_search_changes_displayed_names() {
    replay(WHO_SEARCH);
}

const WHO_SEARCH: &str = r#"
    ToggleGroupFinderFrame(); tick()
    local tab = LFGParentFrame.WhoListingTab
    assert(tab:IsVisible())
    local click = assert(tab:GetScript('OnMouseUp'), 'original Who tab has no mouse handler')
    click(tab,'LeftButton',true); tick()
    local frame = LFGWhoListFrame
    for _, fixture in ipairs({{'alYt','Alyth'},{'Brennor','Brennor'},{'ZzzAuditNobody',false}}) do
        local query, name = unpack(fixture)
        frame.EditBox:SetText(query)
        frame.WhoSearch:Click(); tick()
        local count = name and 1 or 0
        local totals = frame.WhoFrameTotals:GetText() or ''
        assert(totals:find(count..(count == 1 and ' Person Found' or ' People Found'),1,true), 'wrong visible result total for '..query..': '..totals)
        local row = frame.ScrollBox:FindFrameByPredicate(function(_, data)
            return data.info and data.info.fullName == name
        end)
        assert((row and row:IsVisible() or false) == not not name, 'wrong visible Who row for '..query)
    end
"#;

#[test]
fn original_auction_cancel_removes_two_supplied_rows() {
    replay(AUCTION_CANCEL);
}

const AUCTION_CANCEL: &str = r#"
    A_Admin.ClearOwnedAuctions()
    A_Admin.AddOwnedAuction(901,19168,29,1,0,2500,0,2,1800)
    A_Admin.AddOwnedAuction(902,2852,5,1,0,5000,0,2,2400)
    ShowAuctionHouseFrame(); tick()
    AuctionHouseFrame.AuctionsTab:Click(); tick()
    local panel = AuctionHouseFrame.AuctionsFrame
    for i, id in ipairs({901,902}) do
        local function hasAuction(_, index)
            local info = C_AuctionHouse.GetOwnedAuctionInfo(index)
            return info and info.auctionID == id
        end
        local row = panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(hasAuction)
        assert(row and row:IsVisible(), 'owned auction has no visible row: '..id)
        row:Click('LeftButton'); tick()
        assert(panel.CancelAuctionButton:IsEnabled(), 'row click did not enable Cancel Auction')
        panel.CancelAuctionButton:Click(); tick()
        assert(StaticPopup_FindVisible('CANCEL_AUCTION')):GetButton1():Click(); tick()
        assert(C_AuctionHouse.GetNumOwnedAuctions() == 2-i)
        assert(not panel.AllAuctionsList.ScrollBox:FindFrameByPredicate(hasAuction), 'canceled row still visible: '..id)
    end
"#;

#[test]
fn original_action_tooltip_width_includes_wrapped_text() {
    replay(&format!("{HOVER}{TOOLTIP_WIDTH}"));
}

const TOOLTIP_WIDTH: &str = r#"
    for _, id in ipairs({133,19750}) do
        hover(id)
        local width = GameTooltip:GetWidth()
        local line = GameTooltipTextLeft4 -- after the name, the cost and the cast time
        assert(width > GameTooltipTextLeft1:GetUnboundedStringWidth()*1.5 and width < 400, 'wrong tooltip width: '..width)
        assert(line:GetStringHeight() > 0 and GameTooltip:GetHeight() < 150, 'description wrap is not readable')
    end
    hover(133)
    local initialWidth = GameTooltip:GetWidth()
    GameTooltip:SetCustomWordWrapMinWidth(320)
    hover(133)
    local wider = GameTooltip:GetWidth()
    assert(wider > initialWidth and wider >= 320, 'explicit wrap width was not applied')
"#;

#[test]
fn original_fireball_uses_camelot_spell_effects() {
    replay(&format!("{HOVER}{FIREBALL_EFFECTS}"));
}

const FIREBALL_EFFECTS: &str = r#"
    local _, fireball = hover(133)
    local _, power = UnitStat('player',4)
    -- The rows at level 60: 14.8 to 22.8 and 13.5 to 17.5.
    local low, high = fireball:match('(%d+) to (%d+) Fire damage and an additional 2 Fire damage over 4 sec')
    assert(tonumber(low) == math.floor(14.8 + power*0.429),fireball)
    assert(tonumber(high) == math.ceil(22.8 + power*0.429),fireball)
    assert(not fireball:find('critical strike chance',1,true),fireball)
    local _, smite = hover(585)
    local holy_low, holy_high = smite:match('(%d+) to (%d+) Holy damage')
    assert(tonumber(holy_low) == math.floor(13.5 + power*0.429),smite)
    assert(tonumber(holy_high) == math.ceil(17.5 + power*0.429),smite)
"#;

#[test]
fn original_multi_account_friend_hover_displays_supplied_character() {
    for (name, product, icon) in [
        ("Lightbringer", "WoW", 374212),
        ("Silverhand", "D3", 536090),
    ] {
        let env = replay_env();
        {
            let mut sim = env.state().borrow_mut();
            let account = &mut sim.bnet_friends[0].game_accounts[1];
            account.character_name = name.into();
            account.client_program = product.into();
            account.is_online = true;
        }
        env.exec(&format!(
            "{SETUP} local EXPECTED_FRIEND, EXPECTED_ICON = '{name}', '{icon}'\n{FRIEND_HOVER}"
        ))
        .unwrap();
    }
}

const FRIEND_HOVER: &str = r#"
    ToggleFriendsFrame(); tick()
    local f = EnumerateFrames()
    while f and not (f:IsVisible() and f.buttonType == FRIENDS_BUTTON_TYPE_BNET
        and C_BattleNet.GetFriendAccountInfo(f.id).bnetAccountID == 100001
        and f:GetScript('OnEnter')) do f = EnumerateFrames(f) end
    assert(f, 'missing BNet friend row')
    A_Admin.SetMouseOverFrame(f)
    f:GetScript('OnEnter')(f); tick()
    assert(FriendsTooltip:IsVisible(), 'multi-account tooltip hidden')
    assert(FriendsTooltipGameAccount2Name:IsVisible(), "secondary row hidden")
    assert(FriendsTooltipGameAccount2Name:GetText():find(EXPECTED_FRIEND, 1, true),
        FriendsTooltipGameAccount2Name:GetText())
    assert(FriendsTooltipGameAccount2Name:GetText():find(EXPECTED_ICON, 1, true), "missing product icon")
    f:GetScript('OnLeave')(f); ToggleFriendsFrame(); tick()
"#;

#[test]
fn original_placed_macro_hover_displays_distinct_titles() {
    replay(&format!("{ACTION_HOVER_SETUP}{MACRO_HOVER}"));
}

const ACTION_HOVER_SETUP: &str = r#"
    local b = ActionButton12
    local function receive(kind, id, title, subtype)
        A_Admin.ClearActionSlot(b.action)
        A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', b.action); tick()
        assert(b:IsVisible() and not HasAction(b.action))
        b:GetScript('OnReceiveDrag')(b); tick()
        local actualKind, actualID, actualSub = GetActionInfo(b.action)
        assert(actualKind == kind and actualID == id and actualSub == subtype, 'wrong placed action')
        GameTooltip:Hide(); GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(b)
        b:GetScript('OnEnter')(b, true); tick()
        assert(GameTooltip:IsVisible(), 'missing tooltip for '..title)
        assert(GameTooltip:GetLeftLine(1):GetText() == title, 'wrong tooltip for '..title)
        -- The empty nested line of a macro spell gives no row (clean room answer 245).
        if kind == 'macro' and subtype == 'spell' then
            local lines = GameTooltip:GetTooltipData().lines
            assert(lines[1].lineIndex == 0 and lines[2].lineIndex == 1, title)
        end
        b:GetScript('OnLeave')(b); tick()
    end
"#;

const MACRO_HOVER: &str = r#"
    -- R88h271 VERIFIED (70707): a macro resolving to a spell returns
    -- ("macro", spellID, "spell"); only an unresolved macro returns its index.
    -- The name selects the highest known rank: Flash of Light Rank 6 at level 60.
    for _, row in ipairs({{'Heal Audit','#showtooltip Flash of Light\n/cast Flash of Light','Flash of Light',19943},
        {'Judge Audit','#showtooltip Judgement\n/cast Judgement','Judgement',20271},
        {'Hello Audit','/say Hello','Hello Audit'}}) do
        local id = CreateMacro(row[1],134400,row[2],false)
        PickupMacro(id)
        receive('macro', row[4] or id, row[3], row[4] and 'spell' or '')
    end
"#;

#[test]
fn original_placed_companion_hover_displays_distinct_pets() {
    replay(&format!("{ACTION_HOVER_SETUP}{PET_HOVER}"));
}

const PET_HOVER: &str = r#"
    local count = 0
    for i=1,C_PetJournal.GetNumPets() do
        local id, _, owned, _, _, _, _, name = C_PetJournal.GetPetInfoByIndex(i)
        if owned then
            C_PetJournal.PickupPet(id)
            receive('summonpet',id,name)
            count = count + 1
            if count == 2 then break end
        end
    end
    assert(count == 2)
"#;

#[test]
fn original_bag_drag_places_item_action_and_preserves_stack() {
    replay(&format!("{ACTION_HOVER_SETUP}{ITEM_DRAG}"));
}

const ITEM_DRAG: &str = r#"
    A_Admin.ClearBags()
    for _, id in ipairs({6948,19168}) do
        A_Admin.AddBagItem(0,5,id,1); OpenBackpack(); tick()
        local item = bagButton(0,5)
        item:GetScript('OnDragStart')(item,'LeftButton')
        local kind, cursorId = GetCursorInfo()
        assert(kind == 'item' and cursorId == id)
        receive('item', id, C_Item.GetItemNameByID(id))
        assert(not GetCursorInfo(), 'cursor not settled')
        stack(0,5,id,1)
        CloseBackpack(); tick()
    end
"#;

#[test]
fn original_who_filters_change_visible_rows() {
    replay(WHO_FILTERS);
}

const WHO_FILTERS: &str = r#"
    ToggleGroupFinderFrame(); LFGVanilla_ShowFrame(3); tick()
    local f = LFGWhoListFrame
    assert(f:IsVisible())
    local edit = f.EditBox
    edit:SetText('')
    local function submit(count, name)
        edit:GetScript('OnEnterPressed')(edit); tick()
        assert(f.WhoFrameTotals:GetText():find(count..(count == 1 and ' Person Found' or ' People Found'),1,true),
            "expected "..count.." rows, got "..f.WhoFrameTotals:GetText())
        if name then
            local row = f.ScrollBox:FindFrameByPredicate(function(_, data)
                return data.info and data.info.fullName == name
            end)
            assert(row and row:IsVisible(), 'missing Who row '..name)
        end
    end
    local function pick(id, race)
        local dd = f.FilterDropdown
        local picked, seen = nil, 0
        MenuUtil.TraverseMenu(dd:GetMenuDescription(),function(d)
            if d:IsCheckbox() and d:GetData()==id then
                seen = seen + 1
                if seen == (race and 2 or 1) then picked=d; return true end
            end
        end)
        assert(picked)
        dd:Pick(picked,MenuInputContext.MouseButton,'LeftButton')
    end
    submit(2)
    pick(2); submit(1,'Brennor'); pick(2)
    pick(1); submit(1,'Alyth'); pick(1)
    pick(2, true); submit(2); pick(2, true)
    pick(1, true); submit(0); pick(1, true); submit(2)
"#;
