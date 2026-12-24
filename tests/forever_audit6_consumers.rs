#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;

#[test]
fn stance_hover_follows_the_active_class() {
    forever_game_env().exec(STANCES).unwrap();
}

#[test]
fn group_loot_bars_track_independent_deadlines() {
    forever_game_env().exec(ROLL_DEADLINES).unwrap();
}

#[test]
fn party_ready_check_icons_finish_at_the_deadline() {
    forever_game_env().exec(READY_DEADLINE).unwrap();
}

#[test]
fn group_loot_hover_displays_each_rendered_item_link() {
    forever_game_env().exec(ROLL_HOVERS).unwrap();
}

#[test]
fn settings_rows_follow_two_key_reassignments() {
    forever_game_env().exec(KEYBIND_ROWS).unwrap();
}

#[test]
fn recipe_list_displays_two_bag_limited_counts() {
    forever_game_env().exec(CRAFT_COUNT).unwrap();
}

#[test]
fn death_recap_original_button_shows_damage_and_attack_label() {
    forever_game_env().exec(RECAP_ROWS).unwrap();
}

const STANCES: &str = r#"
    for _, case in ipairs({{1, 'Battle Stance'}, {2, 'Devotion Aura'}}) do
        A_Admin.SetPlayerClass(case[1])
        local button = StanceButton1
        assert(button:IsVisible(), 'class stance must appear on the original action bar')
        A_Admin.SetMouseOverFrame(button)
        button:GetScript('OnEnter')(button, true)
        assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText() == case[2],
            'class stance tooltip: expected '..case[2]..', got '..tostring(GameTooltipTextLeft1:GetText()))
    end
"#;

const ROLL_DEADLINES: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.StartLootRoll(77, 60000, 'First', '', 1, 1)
    A_Admin.AdvanceTime(10)
    A_Admin.StartLootRoll(78, 20000, 'Second', '', 1, 1)
    A_Admin.AdvanceTime(5)
    assert(GroupLootFrame1:IsVisible() and GroupLootFrame2:IsVisible())
    assert(GroupLootFrame1.Timer:GetValue() == 45000, 'first roll must show 45 seconds left')
    assert(GroupLootFrame2.Timer:GetValue() == 15000, 'second roll must show 15 seconds left')
    A_Admin.AdvanceTime(20)
    assert(GroupLootFrame1:IsVisible() and GroupLootFrame1.Timer:GetValue() == 25000)
    assert(GetLootRollTimeLeft(78) == 0 and not GroupLootFrame2:IsVisible())
    A_Admin.AdvanceTime(24)
    assert(GroupLootFrame1:IsVisible() and GroupLootFrame1.Timer:GetValue() == 1000)
    A_Admin.AdvanceTime(1)
    assert(GetLootRollTimeLeft(77) == 0 and not GroupLootFrame1:IsVisible())
    assert(GetLootRollTimeLeft(997) == 0)
"#;

const READY_DEADLINE: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1,'Thrynn',2,20)
    A_Admin.SetPartyMember(2,'Kazzara',1,19)
    A_Admin.SetPartyLeader(0)
    local function partyIcons()
        local icons = {}
        for _, member in ipairs({PartyFrame:GetChildren()}) do
            if member:IsVisible() and member.ReadyCheck then icons[#icons+1] = member.ReadyCheck end
        end
        assert(#icons == 2, 'need two original member portraits')
        return icons
    end
    for _, elapsed in ipairs({8, 19}) do
        SlashCmdList.READYCHECK('')
        local duration = GetReadyCheckTimeLeft()
        A_Admin.AdvanceTime(elapsed)
        local icons = partyIcons()
        assert(icons[1]:IsVisible() and icons[1].state == 'waiting')
        assert(GetReadyCheckTimeLeft() == duration-elapsed, 'ready timer must count down')
        A_Admin.AdvanceTime(duration-elapsed-.5)
        assert(GetReadyCheckTimeLeft() == 0 and GetReadyCheckStatus('party1') == 'waiting')
        A_Admin.AdvanceTime(.5)
        assert(GetReadyCheckTimeLeft() == 0 and select('#', GetReadyCheckStatus('party1')) == 0)
        for _, icon in ipairs(icons) do assert(icon.state == 'afk', 'finish event must update portrait') end
    end
"#;

const ROLL_HOVERS: &str = r#"
    local items = {2840, 19168}
    for index, item in ipairs(items) do
        local roll = 80 + index
        local title, link = C_Item.GetItemInfo(item)
        assert(link and GetLootRollItemLink(roll) == nil)
        A_Admin.StartLootRoll(roll, 60000, title, '', 1, 1, link)
        assert(GetLootRollItemLink(roll) == link)
    end
    -- Keep both rolls active so Blizzard fills two cards instead of reusing the first.
    for index, item in ipairs(items) do
        local roll = 80 + index
        local title = C_Item.GetItemInfo(item)
        local card = _G['GroupLootFrame'..index]
        local icon = card.IconFrame
        assert(card.rollID == roll and icon:IsVisible(), 'original card for roll '..roll)
        A_Admin.SetMouseOverFrame(icon)
        icon:GetScript('OnEnter')(icon, true)
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(data and data.id == item and GameTooltip:IsVisible(), 'roll hover needs '..title)
        assert(GameTooltipTextLeft1:GetText() == title, 'visible tooltip title for '..title)
        icon:GetScript('OnLeave')(icon)
        A_Admin.EndLootRoll(roll)
        assert(GetLootRollItemLink(roll) == nil and not C_TooltipInfo.GetLootRollItem(roll))
    end
"#;

const KEYBIND_ROWS: &str = r#"
    A_Admin.SetManualClock(100)
    local function find(categories)
        for _, category in ipairs(categories) do
            if category:GetName() == 'Keybindings' then return category end
            local child = category.subcategories and find(category.subcategories)
            if child then return child end
        end
    end
    local function frameMatching(matches)
        local frame = EnumerateFrames()
        while frame do
            if frame:IsVisible() and matches(frame) then return frame end
            frame = EnumerateFrames(frame)
        end
    end
    local function bindingRow(label)
        return assert(frameMatching(function(frame)
            return frame.Button1 and frame.Button1:IsVisible() and frame.Label and frame.Label.GetText
                and frame.Label:GetText() == label
        end), 'binding row '..label)
    end
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(assert(find(SettingsPanel:GetAllCategories())), true)
    assert(frameMatching(function(frame)
        return frame:IsObjectType('Button') and frame.Text and frame.Text.GetText
            and frame.Text:GetText() == 'Interface Panel'
    end)):Click()
    local character = bindingRow('Toggle Character Pane')
    local bags = bindingRow('Open All Bags')
    local first = assert(GetBindingKey('OPENALLBAGS'))
    local original = assert(GetBindingKey('TOGGLECHARACTER0'))
    assert(first ~= original and GetBindingAction(first) == 'OPENALLBAGS', 'factory bindings need inverse lookup')
    for _, key in ipairs({first, original}) do
        character.Button1:Click('LeftButton')
        KeybindListener:GetScript('OnKeyDown')(KeybindListener, key)
        A_Admin.AdvanceTime(0)
        assert(GetBindingKey('TOGGLECHARACTER0') == key and GetBindingAction(key) == 'TOGGLECHARACTER0')
        assert(character.Button1:GetText() == GetBindingText(key), 'character row must show '..key)
        assert(bags.Button1:GetText() ~= GetBindingText(first), 'old bag row must clear the displaced key')
    end
    LoadBindings(Enum.BindingSet.Default)
    assert(bags.Button1:GetText() == GetBindingText(first) and GetBindingAction(first) == 'OPENALLBAGS')
    assert(character.Button1:GetText() == GetBindingText(original))
"#;

const CRAFT_COUNT: &str = r#"
    local function recipeRow()
        local list = ProfessionsFrame.CraftingPage.RecipeList
        for _, row in ipairs(list.ScrollBox:GetFrames()) do
            if row.Count and row.Label and row.Label:GetText() == 'Copper Chain Pants' and row:IsVisible() then
                return row
            end
        end
        error('Copper Chain Pants recipe row missing')
    end
    A_Admin.SetManualClock(100)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0,5,2840,4)
    OpenProfessionUIToSkillLine(164)
    recipeRow():Click()
    local page = ProfessionsFrame.CraftingPage
    for _, case in ipairs({{4, 1}, {20, 5}}) do
        A_Admin.AddBagItem(0,5,2840,case[1])
        A_Admin.FireEvent('TRADE_SKILL_LIST_UPDATE')
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        A_Admin.AdvanceTime(0.5)
        local label = recipeRow().Count
        local expected = '['..case[2]..']'
        assert(label:IsVisible() and label:GetText():find(expected,1,true), 'visible recipe count '..expected)
        assert(page.CreateAllButton:IsVisible() and page.CreateMultipleInputBox:IsVisible(), 'bulk controls hidden')
        assert(page.CreateAllButton:GetText():find(expected,1,true), 'visible bulk count '..expected)
    end
"#;

const RECAP_ROWS: &str = r#"
    A_Admin.SetPlayerHealth(0,100)
    for _, amount in ipairs({75,21}) do
        A_Admin.SetReleaseTimeRemaining(90)
        A_Admin.ClearDeathRecaps()
        A_Admin.AddDeathRecap(101,true,100,5,amount)
        A_Admin.FireEvent('PLAYER_DEAD')
        local popup = assert(StaticPopup_FindVisible('DEATH'))
        popup:GetButton4():Click()
        local row = assert(DeathRecapFrame.ScrollBox:GetFrames()[1])
        assert(row:IsVisible() and row.DamageInfo.AmountLarge:IsVisible(), 'damage row must finish initialization')
        assert(tostring(row.DamageInfo.AmountLarge:GetText()):find(tostring(-amount),1,true), 'damage must vary with supplied amount')
        assert(row.SpellInfo.Name:IsVisible() and row.SpellInfo.Name:GetText() == TEXT_MODE_A_STRING_ACTION:format('SWING_DAMAGE', ACTION_SWING), 'localized attack label')
        assert(row.SpellInfo.Caster:GetText() == COMBATLOG_UNKNOWN_UNIT, 'separate caster label')
        HideUIPanel(DeathRecapFrame)
    end
"#;

#[test]
fn taxi_destination_click_debits_two_fares_and_signals_departure() {
    let env = forever_game_env();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for fare in [150, 275] {
        env.state().borrow_mut().player.on_taxi = false;
        env.exec(&format!("TaxiFare = {fare}")).unwrap();
        env.exec(TAXI_DEPARTURE).unwrap();
    }
}

const TAXI_DEPARTURE: &str = r#"
    A_Admin.SetMoney(100000)
    local map = 1415
    local function node(slot, name, x, y, kind, routes)
        return {mapID=map,nodeID=900+slot,name=name,atlasName='TaxiNode',textureKit='',faction=0,x=x,y=y,state=kind,slotIndex=slot,isUndiscovered=false,useSpecialIcon=false,isMapLayerTransition=false,cost=TaxiFare,routes=routes}
    end
    A_Admin.SetTaxiMapID(map)
    A_Admin.SetTaxiMapNodes({node(1,'Origin',.2,.3,Enum.FlightPathState.Current),node(2,'Stormwind',.7,.6,Enum.FlightPathState.Reachable,{{sourceSlot=1,destinationSlot=2}})})
    local events = {}
    local listener = CreateFrame('Frame')
    for _, event in ipairs({'PLAYER_MONEY','TAXIMAP_CLOSED','PLAYER_CONTROL_LOST'}) do listener:RegisterEvent(event) end
    listener:SetScript('OnEvent',function(_, event) events[event]=(events[event] or 0)+1 end)
    A_Admin.OpenTaxiMap(Enum.UIMapSystem.Taxi); A_Admin.AdvanceTime(.4)
    assert(TaxiFrame:IsVisible() and TaxiButton2:IsVisible() and TaxiButton2:IsEnabled())
    assert(TaxiNodeCost(2)==TaxiFare and not UnitOnTaxi('player'))
    TaxiButton2:Click()
    assert(GetMoney()==100000 and not UnitOnTaxi('player') and TaxiFrame:IsVisible())
    assert(not next(events), 'request is not completed travel')
    A_Admin.AdvanceTime(.4)
    assert(not TaxiFrame:IsVisible() and UnitOnTaxi('player'))
    assert(GetMoney()==100000-TaxiFare)
    assert(events.PLAYER_MONEY==1 and events.TAXIMAP_CLOSED==1 and events.PLAYER_CONTROL_LOST==1)
    listener:UnregisterAllEvents()
"#;

#[test]
fn bank_cleanup_accept_sorts_two_distinct_slot_fixtures() {
    forever_game_env().exec(BANK_CLEANUP).unwrap();
}
const BANK_CLEANUP: &str = r#"
    A_Admin.SetManualClock(100)
    local t, bag = Enum.BankType.Character, Enum.BagIndex.CharacterBankTab_1
    A_Admin.SetBankViewableTypes({t})
    A_Admin.SetPurchasedBankTabData(t,{{ID=bag,name='Character',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(t,'{"maximumTabs":3}')
    for _, slots in ipairs({{2,5,8},{9,4,7}}) do
        A_Admin.ClearBags()
        SetCVar('bankConfirmTabCleanUp','1')
        A_Admin.AddBagItem(bag,slots[1],19168,1)
        A_Admin.AddBagItem(bag,slots[2],2840,8)
        A_Admin.AddBagItem(bag,slots[3],2840,3)
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
        A_Admin.AdvanceTime(.5)
        local button=BankFrame.BankPanel.AutoSortButton
        assert(BankFrame:IsVisible() and button:IsVisible() and button:IsEnabled())
        button:Click(); A_Admin.AdvanceTime(.5)
        local popup=BankCleanUpConfirmationPopup
        assert(popup:IsVisible()); popup.AcceptButton:Click()
        assert(C_Container.GetContainerItemInfo(bag,slots[1]).itemID==19168, 'request must not complete synchronously')
        assert(not C_Container.GetContainerItemInfo(bag,1))
        A_Admin.AdvanceTime(.5)
        assert(not popup:IsVisible())
        local first, second, third = C_Container.GetContainerItemInfo(bag,1), C_Container.GetContainerItemInfo(bag,2), C_Container.GetContainerItemInfo(bag,3)
        assert(first.itemID==19168 and first.stackCount==1)
        assert(second.itemID==2840 and third.itemID==2840 and second.stackCount+third.stackCount==11)
        for i=4,9 do assert(not C_Container.GetContainerItemInfo(bag,i)) end
    end
"#;

#[test]
fn custom_channel_click_replaces_roster_rows_for_two_channels() {
    forever_game_env().exec(CHANNEL_ROSTER).unwrap();
}
const CHANNEL_ROSTER: &str = r#"
    A_Admin.SetManualClock(100)
    JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders')
    ChannelInvite('Audit Expedition','Selwyn'); ChannelInvite('Audit Outriders','Brakka'); ChannelInvite('Audit Outriders','Neth')
    ToggleChannelFrame(); A_Admin.AdvanceTime(.5)
    for _, case in ipairs({{'Audit Expedition',{'Selwyn'}},{'Audit Outriders',{'Brakka','Neth'}}}) do
        local button
        for _, b in ipairs(ChannelFrame.ChannelList.buttons) do
            if b:IsVisible() and b:GetChannelName()==case[1] then button=b end
        end
        assert(button and button:IsEnabled()); button:Click(); A_Admin.AdvanceTime(.5)
        assert(GetSelectedDisplayChannel()==button:GetChannelID() and GetNumChannelMembers()==#case[2]+1)
        local expected = {[UnitName('player')]=true}
        for _, name in ipairs(case[2]) do expected[name]=true end
        local count=0
        ChannelFrame.ChannelRoster.ScrollBox:ForEachFrame(function(row)
            if row:IsVisible() then
                local name=row:GetMemberName()
                assert(expected[name], 'unexpected row '..tostring(name)); expected[name]=nil; count=count+1
                assert(row.Name:GetText()==name)
            end
        end)
        assert(count==#case[2]+1 and next(expected)==nil)
    end
"#;

const DEAD_PANEL: &str = r#"
    local panels = {CreateFrame('Frame', 'AuditDeadPanelOne', UIParent), CreateFrame('Frame', 'AuditDeadPanelTwo', UIParent)}
    local listener = CreateFrame('Frame')
    local errors = {}
    listener:RegisterEvent('UI_ERROR_MESSAGE')
    listener:SetScript('OnEvent', function(_, _, id, message) errors[#errors+1] = {id, message} end)
    for _, panel in ipairs(panels) do
        panel:SetSize(100, 100)
        panel:Hide()
        RegisterUIPanel(panel, {area='center', pushable=0})
    end
    A_Admin.SetPlayerHealth(0, 100)
    for index, panel in ipairs(panels) do
        ShowUIPanel(panel)
        assert(not panel:IsShown(), 'dead player cannot open panel')
        assert(#errors == index and errors[index][1] == LE_GAME_ERR_PLAYER_DEAD and errors[index][2] == ERR_PLAYER_DEAD, 'expected player dead error')
    end
    A_Admin.SetPlayerHealth(100, 100)
    for _, panel in ipairs(panels) do
        ShowUIPanel(panel)
        assert(panel:IsShown() and #errors == 2, 'living player can open panel without error')
        HideUIPanel(panel)
    end
"#;

#[test]
fn forever_dead_panel_reports_error_only_when_dead() {
    forever_game_env().exec(DEAD_PANEL).unwrap();
}

const INTERRUPT: &str = r#"
    A_Admin.SetQuestLogEntry(92028, 'Interrupt practice', false)
    assert(C_QuestLog.IsOnQuest(92028) and not C_QuestLog.IsComplete(92028))
    local watcher = Class_Interrupt_RPE_Watcher:new()
    for _, spell in ipairs({0, 133, 2139}) do
        A_Admin.SetActionSlot(1, spell)
        assert(ActionButton1.action == 1)
        watcher:EvaluateTutorial()
        local id = watcher._pointerTutorials[#watcher._pointerTutorials]
        local pointer = id and TutorialPointerFrame.InUseFrames[id]
        local shown = pointer ~= nil and pointer:IsShown()
        assert(shown == (spell ~= 2139), 'interrupt tutorial pointer')
    end
"#;

const MEMBER_RECIPE_CLICK: &str = r#"
    local parent = Mixin(CreateFrame('Frame'), CommunitiesFrameMixin)
    parent.selectedClubInfo = {clubType = Enum.ClubType.Guild}
    local list = Mixin(CreateFrame('Frame', nil, parent), CommunitiesMemberListMixin)
    for index, profession in ipairs({164, 165}) do
        local entry = CreateFromMixins(CommunitiesMemberListEntryMixin)
        entry.professionId = profession
        entry.memberInfo = {guid = 'Player-1-0000000' .. index}
        list:OnClubMemberButtonClicked(entry, 'LeftButton')
    end
"#;

const RECIPE_MEMBERS: &str = r#"
    local listing = CreateFrame('Frame', nil, UIParent, 'ProfessionsGuildListingTemplate')
    for _, row in ipairs({{164, 2660, 1, 2660}, {165, 2149, 2, 2152}}) do
        listing:Clear()
        listing:ShowGuildRecipe(row[1], row[2], row[3])
        assert(listing:IsShown() and listing.Container.Spinner:IsShown(), 'recipe lookup must show its spinner')
        assert(listing.recipeID == row[4] and listing.skillLineID == row[1], 'resolved recipe')
    end
"#;

const HEX_CUSTOM_SETS: &str = r#"
    for _, row in ipairs({{'0x1B6B', 7019, '0X1B69', 7017, '-1'}, {'0X1B6E', 7022, '0x1B6F', 7023, '0xFFFFFFFF'}}) do
        local serialized = 'v1 '..row[1]..','..row[3]..',0,0,7022,0,0,7015,7020,7016,7018,7021,70216,'..row[5]..',0,-1,0'
        local slots = assert(TransmogUtil.ParseCustomSetSlashCommand(serialized), 'valid v1 hex custom set')
        assert(slots[INVSLOT_HEAD].appearanceID == row[2], 'wrong hexadecimal helm')
        assert(slots[INVSLOT_SHOULDER].appearanceID == row[4], 'wrong hexadecimal shoulder')
        assert(slots[INVSLOT_MAINHAND].secondaryAppearanceID == -1, 'weapon sentinel must stay signed')
    end
"#;

const ARTIFACT_CANDIDATE: &str = r#"
    SetCVar('professionToolSlotsExampleShown', false)
    SetCVar('professionAccessorySlotsExampleShown', false)
    A_Admin.AddBagItem(0, 1, 120978, 1)
    A_Admin.AddBagItem(0, 2, 7005, 1)
    local artifact = select(2, C_Item.GetItemInfo(120978))
    local ordinary = select(2, C_Item.GetItemInfo(7005))
    local slot = C_TradeSkillUI.GetProfessionInventorySlots()[1] + 1
    A_Admin.SetInventorySlotCandidates(slot, false, {{bagSlot=1,link=artifact},{bagSlot=2,link=ordinary}}, {carriedEnabled=true,carriedCount=2})
    local service = Class_ProfessionGearCheckingService:new()
    local offers = service:GetProfessionGear()
    assert(#offers == 1 and offers[1].ContainerSlot == 2 and offers[1].ItemLink == ordinary, 'only nonartifact candidate reaches tutorial')
"#;

#[test]
fn forever_interrupt_tutorial_tracks_spell() {
    let env = forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.state().borrow_mut().spell_labels.entry(2139).or_default().insert(5901);
    env.exec(INTERRUPT).unwrap();
}

#[test]
fn forever_guild_member_recipe_request_tracks_member() {
    let env = forever_game_env();
    env.exec("local ok, why = C_AddOns.LoadAddOn('Blizzard_Communities'); assert(ok, why)").unwrap();
    env.exec(MEMBER_RECIPE_CLICK).unwrap();
    assert_eq!(env.state().borrow().world.guild_recipe_member_requests,
        vec![("Player-1-00000001".to_owned(), 164), ("Player-1-00000002".to_owned(), 165)]);
}

#[test]
fn forever_guild_recipe_panel_uses_resolved_recipe() {
    let env = forever_game_env();
    env.exec("local ok, why = C_AddOns.LoadAddOn('Blizzard_Professions'); assert(ok, why)").unwrap();
    env.state().borrow_mut().world.guild_recipe_query_results.extend([
        ((164, 2660, Some(1)), 2660), ((165, 2149, Some(2)), 2152),
    ]);
    env.exec(RECIPE_MEMBERS).unwrap();
}

#[test]
fn forever_custom_set_import_decodes_distinct_appearances() {
    let env = forever_game_env();
    env.exec("local ok, why = C_AddOns.LoadAddOn('Blizzard_TransmogShared'); assert(ok, why)").unwrap();
    env.exec(HEX_CUSTOM_SETS).unwrap();
}

#[test]
fn forever_profession_tutorial_excludes_artifact_items() {
    let env = forever_game_env();
    let ordinary = env.state().borrow().item_info(7005).unwrap().clone();
    let artifact = wow_ui_sim::items::ItemInfo { artifact_id: 2, name: "Supplied artifact".into(), ..ordinary };
    env.state().borrow_mut().item_overrides.insert(120978, artifact);
    env.exec(ARTIFACT_CANDIDATE).unwrap();
}

#[test]
fn forever_combat_audio_requests_distinct_kits_and_volumes() {
    let env = forever_game_env();
    for (sound, kit, volume) in [("AnimalsCat", 316401, 35), ("AnimalsChicken", 316406, 80)] {
        env.exec(&format!(
            "local cat = Enum.CombatAudioAlertCategory.General; \
             assert(C_CombatAudioAlert.SetCategoryVolume(cat, {volume})); \
             CombatAudioAlertManager:PlayCombatStateSound(Enum.CooldownViewerSound.{sound}, cat)"
        )).unwrap();
        let state = env.state().borrow();
        let request = state.last_sound_request.as_ref().unwrap();
        assert_eq!(request.sound_kit_id, kit);
        assert_eq!(request.ui_sound_sub_type.as_deref(), Some("Voice"));
        assert_eq!(request.volume_override, Some(f64::from(volume) * 0.01));
    }
}

const PLACE_DRAGONRIDING_ACTIONS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_Tutorials'))
    A_Admin.ClearActionBars()
    local slots = {[6] = ActionButton1, [91] = ActionButton2}
    for i = 1, C_MountJournal.GetNumDisplayedMounts() do
        local id = C_MountJournal.GetDisplayedMountID(i)
        if slots[id] then
            local button = slots[id]
            C_MountJournal.Pickup(i)
            button:GetScript('OnReceiveDrag')(button)
            assert(button:IsVisible() and HasAction(button.action))
            slots[id] = nil
        end
    end
    assert(next(slots) == nil, 'both mounts must be present in the journal')
"#;

const DRAGONRIDING_EXCLUDES_UNCOLLECTED: &str = r#"
    A_Admin.SetMountCollected(91, false)
    local ids = C_MountJournal.GetCollectedDragonridingMounts()
    assert(#ids == 1 and ids[1] == 6, 'eligible uncollected mount must not be returned')
    assert(Class_Dragonriding_RPE_Watcher:GetMountActionButton() == ActionButton1)
"#;

#[test]
fn forever_dragonriding_tutorial_selects_supplied_mount() {
    let env = forever_game_env();
    env.state().borrow_mut().world.dragonriding_mounts = [6, 91].into();
    env.exec(PLACE_DRAGONRIDING_ACTIONS).unwrap();
    for (id, slot) in [(6, 1), (91, 2)] {
        env.state().borrow_mut().world.dragonriding_mounts = [id].into();
        env.exec(&format!("assert(Class_Dragonriding_RPE_Watcher:GetMountActionButton() == ActionButton{slot}, 'the placed mount must reach the tutorial')")).unwrap();
    }
}

#[test]
fn forever_dragonriding_excludes_eligible_uncollected_mount() {
    let env = forever_game_env();
    env.state().borrow_mut().world.dragonriding_mounts = [6, 91].into();
    env.exec(PLACE_DRAGONRIDING_ACTIONS).unwrap();
    env.exec(DRAGONRIDING_EXCLUDES_UNCOLLECTED).unwrap();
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

#[test]
fn forever_merchant_confirmation_sells_distinct_cursor_stacks() {
    forever_game_env().exec(CURSOR_SALE).unwrap();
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

#[test]
fn forever_raf_confirmation_removes_selected_recruit() {
    let env = forever_game_env();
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
