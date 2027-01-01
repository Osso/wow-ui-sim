#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const TRADING_POST: &str = r#"
A_Admin.SetManualClock(100)
A_Admin.SetPerksProgramClientAvailable(true)
A_Admin.SetPerksProgramFeatureEnabled(true)
A_Admin.SetPerksProgramVendorItems([==[[
    {"name":"Probe item one","perksVendorCategoryID":1,"description":"First item","timeRemaining":0,"purchased":false,"refundable":false,"subItemsLoaded":true,"isPurchasePending":false,"doesNotExpire":true,"price":100,"originalPrice":null,"showSaleBanner":false,"perksVendorItemID":101,"itemID":1001,"iconTexture":"Interface/Icons/INV_Misc_QuestionMark","mountID":0,"mountTypeName":"","speciesID":0,"transmogSetID":0,"itemModifiedAppearanceID":0,"subItems":[],"uiGroupInfo":null,"invType":"","quality":1},
    {"name":"Probe item two","perksVendorCategoryID":1,"description":"Second item","timeRemaining":0,"purchased":false,"refundable":false,"subItemsLoaded":true,"isPurchasePending":false,"doesNotExpire":true,"price":200,"originalPrice":null,"showSaleBanner":false,"perksVendorItemID":202,"itemID":1002,"iconTexture":"Interface/Icons/INV_Misc_QuestionMark","mountID":0,"mountTypeName":"","speciesID":0,"transmogSetID":0,"itemModifiedAppearanceID":0,"subItems":[],"uiGroupInfo":null,"invType":"","quality":1}
]]==])
for _, tender in ipairs({777, 1234}) do
    A_Admin.SetPerksProgramCurrencyAmount(tender)
    A_Admin.FireEvent('PERKS_PROGRAM_OPEN')
    A_Admin.AdvanceTime(2)
    local f = PerksProgramFrame
    assert(f:IsVisible() and f.ProductsFrame:IsVisible(), 'Trading Post must be visible')
    assert(not UIParent:IsShown(), 'the fullscreen panel owns the screen')
    assert(f.ProductsFrame.PerksProgramCurrencyFrame.currencyAmount == tender)
    assert(f.vendorItemIDs[1] == 101 and f.vendorItemIDs[2] == 202)
    C_PerksProgram.PickupPerksVendorItem(tender == 777 and 101 or 202)
    assert(C_PerksProgram.GetDraggedPerksVendorItem() ~= 0)
    if tender == 777 then f.FooterFrame.LeaveButton:Click()
    else A_Admin.FireEvent("PERKS_PROGRAM_CLOSE") end
    assert(C_PerksProgram.GetDraggedPerksVendorItem() == 0)
    assert(UIParent:IsVisible() and not f:IsShown(), 'leaving restores the HUD')
end
"#;

prefork_full_ui_case! {
fn trading_post_panel_visible_without_hud(env: &WowLuaEnv) {
    env.exec(TRADING_POST).expect("original Trading Post must own the visible viewport");
}
}

const QUEST_ROW: &str = r#"
local function choose(title, id)
    for button in QuestFrameGreetingPanel.titleButtonPool:EnumerateActive() do
        if button:GetText():find(title, 1, true) and button:IsVisible() then
            button:Click()
            assert(QuestFrameDetailPanel:IsVisible() and not QuestFrameGreetingPanel:IsShown(), 'offer must replace greeting')
            assert(GetQuestID() == id and QuestInfoTitleHeader:GetText() == title, 'selected offer details')
            return
        end
    end
    error('missing offer row '..title)
end
A_Admin.OpenMultiQuestNpc()
choose('Supply Run', 80002)
assert(QuestFrameDeclineButton:IsShown())
A_Admin.SetQuestOfferClassification(81002, '{"autoAccept":true}')
A_Admin.OpenMultiQuestNpc(81002, 'Second supply offer')
choose('Second supply offer', 81002)
assert(not QuestFrameDeclineButton:IsShown())
"#;

prefork_full_ui_case! {
fn quest_greeting_click_replaces_greeting_with_offer(env: &WowLuaEnv) {
    env.exec(QUEST_ROW).expect("original quest greeting buttons must open distinct offers");
}
}

const PVP_OFFER: &str = r#"
local function openOffer(id)
    A_Admin.OpenMultiQuestNpc(id, 'PvP confirmation probe '..id)
    C_GossipInfo.SelectAvailableQuest(id)
    assert(QuestFrameDetailPanel:IsVisible() and GetQuestID() == id, 'offer must be selected')
    assert(select('#', QuestFlagsPVP()) == 1 and type(QuestFlagsPVP()) == 'boolean')
    QuestFrameAcceptButton:Click()
end
openOffer(81011)
assert(not StaticPopup_FindVisible('CONFIRM_ACCEPT_PVP_QUEST'), 'ordinary offer must not need confirmation')
assert(C_QuestLog.IsOnQuest(81011), 'ordinary offer must be accepted')
openOffer(81012)
local popup = assert(StaticPopup_FindVisible('CONFIRM_ACCEPT_PVP_QUEST'), 'PvP offer requires confirmation')
assert(not C_QuestLog.IsOnQuest(81012), 'PvP offer accepted before confirmation')
popup:GetButton1():Click()
assert(C_QuestLog.IsOnQuest(81012), 'confirmed PvP offer must be accepted')
assert(select('#', QuestFlagsPVP()) == 1)
"#;

prefork_full_ui_case! {
fn quest_accept_confirmation_follows_offer_pvp_flag(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.quest_log_entries.abandon_record_flags.insert(81011, 4096);
        sim.quest_log_entries.abandon_record_flags.insert(81012, 8192 | 4096);
        sim.quest_log_entries.abandon_record_flags.insert(81015, 8192);
    }
    env.exec(PVP_OFFER).unwrap();
    env.state().borrow_mut().player.quest_pvp_gate_blocked = true;
    env.exec(r#"
        A_Admin.OpenMultiQuestNpc(81015, 'Blocked PvP gate probe')
        C_GossipInfo.SelectAvailableQuest(81015)
        assert(QuestFrameDetailPanel:IsVisible() and GetQuestID() == 81015)
        QuestFrameAcceptButton:Click()
        assert(not StaticPopup_FindVisible('CONFIRM_ACCEPT_PVP_QUEST'))
        assert(C_QuestLog.IsOnQuest(81015), 'blocked PvP gate permits ordinary acceptance')
    "#).unwrap();
}
}

const AUTO_ACCEPT: &str = r#"
    for _, id in ipairs({81013, 81014}) do
        A_Admin.SetQuestOfferClassification(id, '{"autoAccept":true}')
        A_Admin.OpenMultiQuestNpc(id, 'Auto accept probe '..id)
        C_GossipInfo.SelectAvailableQuest(id)
        assert(QuestFrame.autoQuest and QuestFrameDetailPanel:IsVisible(), 'auto-accept offer must be displayed')
        QuestFrameAcceptButton:Click()
        assert(C_QuestLog.IsOnQuest(id), 'acknowledged offer must be in the log')
        assert(not QuestFrameDetailPanel:IsVisible(), 'acknowledgment must close current offer')
    end
"#;

prefork_full_ui_case! {
fn auto_accept_acknowledges_each_current_offer(env: &WowLuaEnv) {
    env.exec(AUTO_ACCEPT).unwrap();
}
}

const CLEAR_FOCUS: &str = r#"
    local first = CreateFrame('EditBox', nil, UIParent)
    local second = CreateFrame('EditBox', nil, UIParent)
    for _, box in ipairs({first, second}) do
        box:SetAutoFocus(false)
        box:SetFocus()
        assert(box:HasFocus(), 'setup focused edit box')
        GameEvent.HandleGlobalMouseEvent(nil, 'GLOBAL_MOUSE_DOWN', 'RightButton')
        assert(box:HasFocus(), 'right click preserves focus')
        GameEvent.HandleGlobalMouseEvent(nil, 'GLOBAL_MOUSE_DOWN', 'LeftButton')
        assert(not box:HasFocus(), 'outside left click clears current focus')
    end
"#;

prefork_full_ui_case! {
fn outside_click_releases_each_current_keyboard_focus(env: &WowLuaEnv) {
    env.state().borrow_mut().hovered_frame = None;
    env.exec(CLEAR_FOCUS).unwrap();
}
}

const SPEC_ACTIVATION: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_PlayerSpells'))
    PlayerSpellsFrame:SetTab(PlayerSpellsFrame.specTabID)
    PlayerSpellsFrame:Show()
    local frame = PlayerSpellsFrame.SpecFrame
    assert(frame:IsVisible())
    assert(select('#', IsSpecializationActivateSpell(activationSpell)) == 1)
    frame:SetSpecActivateStarted(2)
    assert(frame:IsActivateInProgress() and frame.DisabledOverlay:IsShown())
    frame:OnEvent('UNIT_SPELLCAST_INTERRUPTED', 'player', 'Cast-unrelated', unrelatedSpell)
    assert(frame:IsActivateInProgress() and frame.DisabledOverlay:IsShown(), 'unrelated interruption must not cancel activation')
    frame:OnEvent('UNIT_SPELLCAST_INTERRUPTED', 'player', 'Cast-spec', activationSpell)
    assert(not frame:IsActivateInProgress() and not frame.DisabledOverlay:IsShown(), 'activation interruption must release overlay')
"#;

prefork_full_ui_case! {
fn specialization_overlay_distinguishes_interrupted_spell(env: &WowLuaEnv) {
    for (activation, unrelated) in [(200749, 133), (133, 200749)] {
        env.state().borrow_mut().player.specialization_activation_spell_id = activation;
        env.exec(&format!("local activationSpell, unrelatedSpell = {activation}, {unrelated}\n{SPEC_ACTIVATION}")).unwrap();
    }
}
}

const REPORT_SUBMISSION: &str = r#"
    local listener = CreateFrame('Frame', nil, UIParent)
    local results = {}
    listener:RegisterEvent('REPORT_PLAYER_RESULT')
    listener:SetScript('OnEvent', function(_, _, result, reportType) results[#results+1] = {result, reportType} end)
    for _, kind in ipairs({Enum.ReportType.Friend, Enum.ReportType.CraftingOrder}) do
        if kind == Enum.ReportType.Friend then
            ReportFrame.reportInfo = ReportInfo:CreateReportInfoFromType(kind)
            ReportFrame.reportPlayerLocation = PlayerLocation:CreateFromBattleNetID(91)
        else
            ReportFrame.reportInfo = ReportInfo:CreateCraftingOrderReportInfo(kind, '42')
            ReportFrame.reportPlayerLocation = PlayerLocation:CreateFromGUID('Player-1-00000042')
        end
        ReportFrame.selectedMajorType = Enum.ReportMajorCategory.InappropriateName
        ReportFrame.minorCategoryFlags:ClearAll()
        ReportFrame.Comment.EditBox:SetText('Report probe '..kind)
        ReportFrame:SendReport()
        assert(results[#results][1] == Enum.SendReportResult.Success and results[#results][2] == kind, 'report response must preserve the submitted type')
        assert(ReportFrame.ThankYouText:IsShown(), 'original report confirmation must show')
    end
    assert(#results == 2)
"#;

prefork_full_ui_case! {
fn report_frame_submits_distinct_report_types(env: &WowLuaEnv) {
    env.exec(REPORT_SUBMISSION).unwrap();
    let sim = env.state().borrow();
    let reports = &sim.submitted_reports;
    assert_eq!(reports.len(), 2);
    assert_ne!(reports[0].comment, reports[1].comment);
    assert_eq!(reports[0].battle_net_id, Some(91));
    assert_eq!(reports[1].target_guid.as_deref(), Some("Player-1-00000042"));
    assert_eq!(reports[1].crafting_order_id.as_deref(), Some("42"));
}
}

prefork_full_ui_case! {
fn retail_equipment_click_opens_each_socketed_item(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    env.exec(include_str!("fixtures/forever_visible_ui_22/socket.lua")).unwrap();
}
}

const ISLAND_QUEUE: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_IslandsQueueUI'))
    local selector = IslandsQueueFrame.DifficultySelectorFrame
    A_Admin.SetIslandsQueueScenario(3,nil,'[{"difficultyId":1,"previewRewardQuestId":54321},{"difficultyId":2,"previewRewardQuestId":54322}]',nil)
    for _, difficulty in ipairs({1,2}) do
        selector:SetActiveDifficulty({difficulty=difficulty})
        selector:OnQueueClick()
        assert(A_Admin.GetIslandQueueRequests()[difficulty] == difficulty, 'queue must retain selected difficulty')
    end
    assert(#A_Admin.GetIslandQueueRequests() == 2)
"#;

prefork_full_ui_case! {
fn island_queue_submits_selected_difficulties(env: &WowLuaEnv) {
    env.exec(ISLAND_QUEUE).unwrap();
}
}

prefork_full_ui_case! {
fn insanity_bar_projects_each_supplied_form_state(env: &WowLuaEnv) {
    env.exec("A_Admin.AddBuff(21562, 'Other aura', 135987, 0, 1)").unwrap();
    for (input, active) in [
        ("A_Admin.AddBuff(194249, 'Voidform', 135987, 0, 1)", true),
        ("A_Admin.RemoveBuff(194249)", false),
    ] {
        env.exec(input).unwrap();
        env.exec("InsanityBarFrame:OnEvent('UNIT_AURA', 'player'); assert(select('#', IsInsane()) == 1 and type(IsInsane()) == 'boolean')").unwrap();
        let state: (bool, bool, bool) = env.eval("return InsanityBarFrame.PortraitGlow:IsShown(), InsanityBarFrame.FillOverlay:IsShown(), InsanityBarFrame.InsanityAnims:IsPlaying()").unwrap();
        assert_eq!(state, (active, active, active));
    }
}
}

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

prefork_full_ui_case! {
fn profession_tutorial_rejects_artifact_candidate(env: &WowLuaEnv) {
    env.exec(ARTIFACT_CANDIDATE).unwrap();
}
}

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

prefork_full_ui_case! {
fn blocked_dead_panels_publish_error_without_blocking_living_player(env: &WowLuaEnv) {
    env.exec(DEAD_PANEL).unwrap();
}
}

const ROLE_CHECK: &str = r#"
A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD, 1, 5, 5, false)
A_Admin.FireEvent('LFG_ROLE_CHECK_SHOW', false)
assert(LFDRoleCheckPopup:IsVisible(), 'dungeon role check popup must be visible')
assert(LFDRoleCheckPopup.Text:GetText() == CONFIRM_YOUR_ROLE)
assert(LFDRoleCheckPopupDescriptionText:GetText():find(MULTIPLE_DUNGEONS, 1, true))
A_Admin.FireEvent('LFG_ROLE_CHECK_HIDE')
assert(not LFDRoleCheckPopup:IsShown())
A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD, 2, 4, 4, false, ExampleActivity.dungeon, 20, true)
A_Admin.SetLFGRoleCheckAvailability(6, 4)
A_Admin.FireEvent('LFG_ROLE_CHECK_SHOW', true)
assert(LFDRoleCheckPopup:IsVisible() and LFDRoleCheckPopup.Text:GetText() == REQUEUE_CONFIRM_YOUR_ROLE)
local name = C_LFGList.GetActivityFullName(ExampleActivity.dungeon)
assert(name and LFDRoleCheckPopupDescriptionText:GetText():find(name, 1, true))
assert(LFDRoleCheckPopupDescription.SubText:IsShown())
assert(LFDRoleCheckPopupRoleButtonTank.lockedIndicator:IsShown())
assert(LFDRoleCheckPopupRoleButtonDPS.alert:IsShown())
"#;

prefork_full_ui_case! {
fn lfd_role_check_popup_shows_initial_and_requeue(env: &WowLuaEnv) {
    crate::common::example_activities::name_example_activities(env);
    env.exec(ROLE_CHECK).expect("original dungeon role dialog must open on role-check event");
}
}

const CHANNEL_ROWS: &str = r#"
JoinChannelByName('Audit Alpha')
ToggleChannelFrame()
"#;

prefork_full_ui_case! {
fn channel_list_renders_joined_channels(env: &WowLuaEnv) {
    env.exec(CHANNEL_ROWS).expect("open original ChannelFrame");
    env.fire_on_update(0.016).expect("update channel rows");
    assert!(env.eval::<bool>(r#"for _,b in ipairs(ChannelFrame.ChannelList.buttons or {}) do
        if b:IsVisible() and b:GetChannelName() == 'Audit Alpha' then return true end end return false"#).unwrap());
    env.exec("JoinChannelByName('Audit Beta'); A_Admin.SetChatChannelGroup('Audit Beta', Enum.ChatChannelType.PublicParty); A_Admin.FireEvent('CHANNEL_UI_UPDATE')").unwrap();
    env.fire_on_update(0.016).expect("update changed channel rows");
    assert!(env.eval::<bool>(r#"for _,b in ipairs(ChannelFrame.ChannelList.buttons or {}) do
        if b:IsVisible() and b:GetChannelName() == 'Audit Beta' then return b:GetCategory() == 'CHANNEL_CATEGORY_GROUP' end end return false"#).unwrap());
}
}

const TAXI_ROUTE: &str = r#"
local function node(mapID, slot, name, x, y, kind, routes)
    return {mapID=mapID,nodeID=901+slot,name=name,atlasName='TaxiNode',textureKit='',faction=0,
        x=x,y=y,state=kind,slotIndex=slot,isUndiscovered=false,useSpecialIcon=false,
        isMapLayerTransition=false,cost=15,routes=routes}
end
for _, row in ipairs({{985,.4,137028},{986,.6,137029}}) do
    local mapID, x, texture = unpack(row)
    A_Admin.SetTaxiMapID(mapID)
    A_Admin.SetTaxiMapNodes({node(mapID,1,'Alpha',.2,.3,Enum.FlightPathState.Current),
        node(mapID,2,'Beta',x,.5,Enum.FlightPathState.Reachable,{{sourceSlot=1,destinationSlot=2}})})
    A_Admin.OpenTaxiMap(Enum.UIMapSystem.Taxi)
    assert(TaxiFrame:IsVisible() and TaxiButton2 and TaxiButton2:IsVisible(), 'reachable destination rendered')
    assert(TaxiFrame.InsetBg:GetTexture() == texture, "continent art follows map assignment")
    local _, _, _, px, py = TaxiButton2:GetPoint(1)
    assert(math.abs(px-580*x) < 1 and math.abs(py-290) < 1, 'destination uses supplied coordinates')
    CloseTaxiMap()
end
"#;

prefork_full_ui_case! {
fn legacy_taxi_map_draws_supplied_destinations(env: &WowLuaEnv) {
    env.exec(TAXI_ROUTE).expect("original TaxiFrame draws different coordinates");
}
}

const CONVERSION: &str = r#"
A_Admin.AddBagItem(0,1,6948,1)
A_Admin.AddBagItem(0,2,158923,1)
for _, accepted in ipairs({6948,158923}) do
    local title = 'Convert '..accepted
    A_Admin.SetItemInteractionScenario(Enum.UIItemInteractionType.ItemConversion,{accepted},1,901,
        '{"titleText":"'..title..'","buttonText":"Convert","description":"Choose a supplied item"}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemInteraction)
    local f=ItemInteractionFrame
    assert(f:IsVisible() and f:GetTitleText():GetText() == title, 'interaction title from supplied descriptor')
    assert(f.ButtonFrame.ActionButton:GetText() == 'Convert')
    for slot,id in ipairs({6948,158923}) do
        local loc=ItemLocation:CreateFromBagAndSlot(0,slot)
        local match=ItemButtonUtil.GetItemContextMatchResultForItem(loc)
        assert(match == (id == accepted and ItemButtonUtil.ItemContextMatchResult.Match or ItemButtonUtil.ItemContextMatchResult.Mismatch))
    end
    HideUIPanel(f)
end
"#;

prefork_full_ui_case! {
fn item_conversion_filter_and_title_follow_supplied_interaction(env: &WowLuaEnv) {
    env.exec(CONVERSION).expect("original conversion panel and bag context must use scenario data");
}
}

const TABARD: &str = r#"
A_Admin.SetTabardVendorScenario(true, false, 134400, 134414, 134414, 134400)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.GuildTabardVendor)
assert(TabardFrame:IsVisible() and TabardFrameCostFrame:IsShown(), 'guild vendor must show controls and cost')
assert(TabardFrameCostMoneyFrame.staticMoney == 100000 and GetTabardCreationCost() == 100000)
assert(TabardFrameEmblemTopLeft:GetTexture() == 134400)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134414)
TabardFrameCustomization1RightButton:Click()
assert(TabardFrameEmblemTopLeft:GetTexture() == 134414 and TabardFrameEmblemBottomLeft:GetTexture() == 134400)
assert(TabardModel:GetUpperEmblemFile() == 134414 and TabardModel:GetLowerEmblemFile() == 134400)
local pending = 0
local listener = CreateFrame('Frame')
listener:RegisterEvent('TABARD_SAVE_PENDING')
listener:SetScript('OnEvent', function() pending = pending + 1 end)
local errors = {}
local watcher = CreateFrame('Frame')
watcher:RegisterEvent('UI_ERROR_MESSAGE')
watcher:SetScript('OnEvent', function(_, _, _, text) errors[#errors + 1] = text end)
A_Admin.JoinGuild('Heroes', 'Officer', 3)
TabardModel:Save()
assert(pending == 0, 'no permission, no save')
A_Admin.SetTabardVendorScenario(true, true, 134400, 134414)
TabardModel:Save()
assert(pending == 1, 'a permitted save waits for the server')
errors = {}
A_Admin.LeaveGuild()
TabardModel:Save()
assert(pending == 1 and errors[#errors] == ERR_GUILDEMBLEM_NOGUILD, 'no guild, no save')
HideUIPanel(TabardFrame)
A_Admin.SetTabardVendorScenario(false, false, 134414, 134400)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.PersonalTabardVendor)
assert(TabardFrame:IsVisible() and not TabardFrameCostFrame:IsShown(), 'personal vendor hides guild cost')
assert(TabardFrameEmblemTopLeft:GetTexture() == 134414)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134400)
"#;

prefork_full_ui_case! {
fn tabard_vendor_opens_supplied_variant_controls(env: &WowLuaEnv) {
    env.exec(TABARD).expect("original guild and personal tabard vendors must show their controls");
}
}

const ISLANDS: &str = r#"
A_Admin.SetPartySize(2)
for _, maxSize in ipairs({GetNumGroupMembers(), GetNumGroupMembers()+1}) do
    local text = maxSize == GetNumGroupMembers() and 'Dread Chain' or 'Skittering Hollow'
    local atlas = maxSize == GetNumGroupMembers() and 'islands-queue-card-dreadchain' or 'islands-queue-card-skitteringhollow'
    A_Admin.SetIslandsQueueScenario(maxSize, nil, nil,
        '[{"widgetId":9101,"text":"'..text..'","frameTextureKit":"'..atlas..'","textureKit":""}]')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.IslandQueue)
    local f=IslandsQueueFrame
    assert(f:IsVisible())
    local label=maxSize == GetNumGroupMembers() and ISLANDS_QUEUE_SET_SAIL or ISLANDS_QUEUE_FIND_CREW
    assert(f.DifficultySelectorFrame.QueueButton:GetText() == label, 'group capacity controls queue label')
    local card = f.IslandCardsFrame.widgetFrames[9101]
    assert(card and card:IsVisible() and card.Text:GetText() == text, 'supplied scouting card text')
    assert(card.Background:GetAtlas() == atlas, 'supplied scouting card art')
    HideUIPanel(f)
end
"#;

prefork_full_ui_case! {
fn islands_queue_label_tracks_supplied_group_capacity(env: &WowLuaEnv) {
    env.exec(ISLANDS).expect("original island queue label must reflect supplied capacity");
}
}

const EMPTY_UPGRADE: &str = r#"
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemUpgrade)
local f=ItemUpgradeFrame
assert(f:IsVisible() and f.ItemInfo.MissingItemText:IsShown())
assert(not f.ItemInfo.Dropdown:IsShown() and not f.ItemInfo.UpgradeTo:IsShown(), 'empty selector must not cover instruction')
assert(not f.UpgradeButton:IsEnabled())
A_Admin.AddBagItem(0,1,6948,1)
A_Admin.FireEvent('BAG_UPDATE',0)
assert(f.ItemInfo.MissingItemText:IsShown() and not f.ItemInfo.Dropdown:IsShown())
A_Admin.AddBagItem(0,2,19019,1)
A_Admin.SetItemUpgradePreview(19019,[==[{
    "currentItemLevel":200,"isPvpItemLevel":false,
    "info":{"iconID":135349,"name":"Supplied upgrade item","itemUpgradeable":true,
    "displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,
    "minItemLevel":200,"maxItemLevel":204,"upgradeCostTypesForSeason":[],
    "upgradeLevelInfos":[
        {"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},
        {"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":4,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}
    ]}}]==])
C_ItemUpgrade.SetItemUpgradeFromLocation(ItemLocation:CreateFromBagAndSlot(0,2))
assert(not f.ItemInfo.MissingItemText:IsShown() and f.ItemInfo.Dropdown:IsShown(), 'supplied selection replaces instruction')
assert(f.ItemInfo.ItemName:GetText():find('Supplied upgrade item',1,true))
C_ItemUpgrade.ClearItemUpgrade()
assert(f.ItemInfo.MissingItemText:IsShown() and not f.ItemInfo.Dropdown:IsShown())
"#;

prefork_full_ui_case! {
fn item_upgrade_empty_instruction_excludes_selector(env: &WowLuaEnv) {
    env.exec(EMPTY_UPGRADE).expect("original empty item upgrade view must hide selector");
}
}

const SPELL_ITEM_CONDITION: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXMLUtil'))
A_Admin.ClearBags()
A_Admin.SetItemLocationInputs(200, true, {})
A_Admin.AddBagItem(0, 1, 6948, 1)
A_Admin.AddBagItem(0, 2, 6948, 1)
local a = ItemLocation:CreateFromBagAndSlot(0, 1)
local b = ItemLocation:CreateFromBagAndSlot(0, 2)
local result = ItemButtonUtil.ItemContextMatchResult
local check = ItemButtonUtil.GetItemContextMatchResultForItem
A_Admin.SetSpellItemConditionMatch(1719, a, true)
A_Admin.SetOwnedItemContext(a, '{"targetSpellId":1719,"matchesEnchanting":true}')
A_Admin.SetSpellItemConditionMatch(20154, b, true)
for _, scenario in ipairs({{1719, a, b}, {20154, b, a}}) do
    A_Admin.SetPendingTargetSpell(scenario[1], false, false, false, true)
    assert(check(scenario[2]) == result.Match, 'eligible owned copy did not match pending spell')
    assert(check(scenario[3]) == result.Mismatch, 'same item ID inherited eligibility')
end
SpellStopTargeting()
assert(not C_Item.DoesItemMatchSpellItemCondition(b), 'canceled spell still matched')
A_Admin.SetPendingTargetSpell(1719, true, false, false, false)
assert(check(a) == result.Match, 'original enchanting filter rejected supplied match')
assert(not C_Item.DoesItemMatchSpellItemCondition(a), 'enchanting flag activated item condition')
A_Admin.SetSpellItemConditionMatch(1719, a, false)
assert(check(a) == result.Match, 'clearing item condition removed enchanting match')
A_Admin.SetPendingTargetSpell(1719, false, false, false, true)
assert(check(a) == result.Mismatch, 'cleared item condition still matched')
"#;

prefork_full_ui_case! {
fn original_bag_filter_matches_pending_spell_and_owned_identity(env: &WowLuaEnv) {
    env.exec(SPELL_ITEM_CONDITION).expect("original bag filter distinguishes spell item conditions");
}
}

const OWNED_CONTEXT_MATCHES: &str = r#"
A_Admin.ClearBags()
A_Admin.AddBagItem(0,1,6948,1)
A_Admin.AddBagItem(0,2,6948,1)
local first=ItemLocation:CreateFromBagAndSlot(0,1)
local second=ItemLocation:CreateFromBagAndSlot(0,2)
local match=ItemButtonUtil.ItemContextMatchResult
local function check(selected, other)
    assert(ItemButtonUtil.GetItemContextMatchResultForItem(selected)==match.Match)
    assert(ItemButtonUtil.GetItemContextMatchResultForItem(other)==match.Mismatch)
end
local function supply(selected, other)
    A_Admin.SetOwnedItemContext(other,'{}')
    A_Admin.SetOwnedItemContext(selected,[[{"canScrap":true,"corrupted":true,"targetSpellId":12345,"matchesEnchanting":true,"matchesTrackJump":true,"matchesBonusTree":true}]])
end
for _,pair in ipairs({{first,second},{second,first}}) do
    local selected,other=unpack(pair)
    supply(selected,other)
    for _,flags in ipairs({{true,false,false},{false,true,false},{false,false,true}}) do
        A_Admin.SetPendingTargetSpell(12345,unpack(flags))
        check(selected,other)
        A_Admin.SetPendingTargetSpell(54321,unpack(flags))
        assert(ItemButtonUtil.GetItemContextMatchResultForItem(selected)==match.Mismatch)
    end
    A_Admin.SetPendingTargetSpell(12345,false,false,false)
    A_Admin.SetItemInteractionScenario(Enum.UIItemInteractionType.CleanseCorruption,{6948},1,901,
        '{"titleText":"Cleanse","buttonText":"Cleanse","description":"Choose an item"}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemInteraction)
    assert(ItemInteractionFrame:IsShown())
    check(selected,other)
    HideUIPanel(ItemInteractionFrame)
end
C_AddOns.LoadAddOn('Blizzard_ScrappingMachineUI')
for i,pair in ipairs({{first,second},{second,first}}) do
    local selected,other=unpack(pair)
    supply(selected,other)
    local name='Scrapper '..i
    A_Admin.SetScrappingMachineName(name)
    ShowUIPanel(ScrappingMachineFrame)
    assert(ScrappingMachineFrame:IsShown() and ScrappingMachineFrame:GetTitleText():GetText()==name)
    check(selected,other)
    HideUIPanel(ScrappingMachineFrame)
end
"#;

prefork_full_ui_case! {
fn owned_item_context_original_bag_filter(env: &WowLuaEnv) {
    env.exec(OWNED_CONTEXT_MATCHES).expect("original bag filter follows item identity and spell");
}
}

const CONVERSION_ICON: &str = r#"
A_Admin.ClearBags()
A_Admin.SetItemLocationInputs(105,false,{})
A_Admin.AddBagItem(0,1,6948,1)
local loc=ItemLocation:CreateFromBagAndSlot(0,1)
A_Admin.SetItemInteractionScenario(Enum.UIItemInteractionType.ItemConversion,{6948},1,901,
    '{"titleText":"Convert","buttonText":"Convert","description":"Choose an item"}')
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemInteraction)
local frame=ItemInteractionFrame
local output=frame.ItemConversionFrame.ItemConversionOutputSlot
for _,icon in ipairs({134400,134414}) do
    A_Admin.SetOwnedItemContext(loc,'{"conversionOutputIcon":'..icon..'}')
    assert(C_ItemInteraction.SetPendingItem(loc))
    output:RefreshIcon()
    assert(GetItemButtonIconTexture(output):GetTexture()==icon)
    C_ItemInteraction.ClearPendingItem()
end
HideUIPanel(frame)
"#;

prefork_full_ui_case! {
fn owned_item_context_original_conversion_icon(env: &WowLuaEnv) {
    env.exec(CONVERSION_ICON).expect("original conversion icon follows supplied output");
}
}

const OWNED_CORRUPTION_GLOW: &str = r#"
A_Admin.EquipItem(1,221125)
local loc=ItemLocation:CreateFromEquipmentSlot(1)
for _,flag in ipairs({true,false}) do
    A_Admin.SetOwnedItemContext(loc,'{"corruptionRelated":'..tostring(flag)..'}')
    CharacterHeadSlot:UpdateCorruptedGlow(loc,true)
    assert(CharacterHeadSlot.CorruptedHighlightTexture:IsShown()==flag)
end
"#;

prefork_full_ui_case! {
fn owned_item_context_original_corruption_glow(env: &WowLuaEnv) {
    env.exec(OWNED_CORRUPTION_GLOW).expect("original paper doll glow follows supplied corruption state");
}
}

const CLASS_SET_REWARD: &str = r#"
C_AddOns.LoadAddOn('Blizzard_WeeklyRewards')
for _,class in ipairs({2,1}) do
    A_Admin.SetPlayerClass(class)
    local activity={type=Enum.WeeklyRewardChestThresholdType.Activities,rewards={{type=Enum.CachedRewardType.Item,id=211993}}}
    assert(select(16,C_Item.GetItemInfo(211993)))
    local found=WeeklyRewardsFrame:FindFirstNonRaidActivityWithClassSetReward({activity})
    assert((found==activity.type)==(class==2))
end
"#;

prefork_full_ui_case! {
fn owned_item_context_original_class_set_reward(env: &WowLuaEnv) {
    env.exec(CLASS_SET_REWARD).expect("original Great Vault class set check follows player class");
}
}

const AZERITE_VIEW_POWERS: &str = r#"
A_Admin.EquipItem(1,221125)
local class=select(3,UnitClass('player'))
A_Admin.SetAzeriteEmpoweredCatalog(string.format('{"heartEquipped":true,"heartPowerLevel":15,"powers":{"10":{"spellID":853,"specs":[]},"20":{"spellID":100,"specs":[]},"30":{"spellID":116,"specs":[]}},"items":{"221125":{"%d":[{"azeritePowerIDs":[10],"unlockLevel":5},{"azeritePowerIDs":[20],"unlockLevel":10},{"azeritePowerIDs":[30],"unlockLevel":15}]}}}',class))
local loc=ItemLocation:CreateFromEquipmentSlot(1)
assert(C_AzeriteEmpoweredItem.IsAzeriteEmpoweredItem(loc))
SetModifiedClick('EXPANDITEM','SHIFT')
assert(IsModifiedClick('EXPANDITEM'))
A_Admin.SetOwnedItemContext(loc,'{"canViewPowers":false}')
PaperDollItemSlotButton_OnModifiedClick(CharacterHeadSlot,'RightButton')
assert(not AzeriteEmpoweredItemUI or not AzeriteEmpoweredItemUI:IsShown())
A_Admin.SetOwnedItemContext(loc,'{"canViewPowers":true}')
PaperDollItemSlotButton_OnModifiedClick(CharacterHeadSlot,'RightButton')
assert(AzeriteEmpoweredItemUI:IsShown())
"#;

prefork_full_ui_case! {
fn owned_item_context_original_azerite_view(env: &WowLuaEnv) {
    env.state().borrow_mut().modifier_keys.shift=true;
    env.exec(AZERITE_VIEW_POWERS).expect("original paper doll gates Azerite preview");
}
}
