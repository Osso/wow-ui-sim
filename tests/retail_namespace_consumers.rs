//! Original Blizzard consumer regressions and namespace profile checks.
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_client_scene_events_filter_the_target_frame(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetTarget('Scene observer', 80, 1, false)
        local baseline = TargetFrame:IsVisible()
        assert(baseline, 'original target frame is visible before the scene')
        local default, minigame = Enum.ClientSceneType.DefaultSceneType, Enum.ClientSceneType.MinigameSceneType
        assert(not C_ClientScene.IsSceneTypeActive())
        A_Admin.SetClientSceneActive(default, true)
        assert(C_ClientScene.IsSceneTypeActive(nil) and not C_ClientScene.IsSceneTypeActive(minigame))
        assert(TargetFrame:IsVisible(), 'default scene leaves unit frames visible')
        A_Admin.SetClientSceneActive(minigame, true)
        assert(C_ClientScene.IsSceneTypeActive(default) and C_ClientScene.IsSceneTypeActive(minigame))
        assert(not TargetFrame:IsVisible(), 'minigame scene hides the original target frame')
        A_Admin.SetClientSceneActive(minigame, false)
        assert(TargetFrame:IsVisible(), 'scene close restores the original target frame')
        A_Admin.SetClientSceneActive(default, false)
        assert(not C_ClientScene.IsSceneTypeActive())
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_dungeon_finder_shows_dungeon_specific_shortage_icons(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetPartySize(0)
        assert(not IsInGroup(LE_PARTY_CATEGORY_HOME), 'original role incentives require a solo player')
        PVEFrame_ToggleFrame()
        assert(LFDQueueFrame:IsVisible(), 'original dungeon finder is visible')
        local tank = LFDQueueFrameRoleButtonTank.incentiveIcon
        local healer = LFDQueueFrameRoleButtonHealer.incentiveIcon
        local dps = LFDQueueFrameRoleButtonDPS.incentiveIcon
        LFDQueueFrame_SetType(2748)
        assert(not tank:IsShown() and not healer:IsShown() and not dps:IsShown(), 'no unsupplied incentives')
        assert(select('#', GetLFGRoleShortageRewards(2748, LFG_ROLE_SHORTAGE_RARE)) == 8)
        assert(select('#', GetLFGRoleShortageRewards(0, LFG_ROLE_SHORTAGE_RARE)) == 0)
        A_Admin.SetLfgRoleShortage(2748, LFG_ROLE_SHORTAGE_RARE, true, true, false, false, 0, 250000, 0)
        A_Admin.SetLfgRoleShortage(2516, LFG_ROLE_SHORTAGE_PLENTIFUL, true, false, true, false, 0, 100000, 0)
        LFDQueueFrame_SetType(2748)
        assert(tank:IsVisible() and not healer:IsShown() and not dps:IsShown(), 'Midnight heroic tank incentive')
        LFDQueueFrame_SetType(2516)
        assert(not tank:IsShown() and healer:IsVisible() and not dps:IsShown(), 'War Within healer incentive')
        A_Admin.SetPartySize(1)
        LFDQueueFrame_SetType(2516)
        assert(not healer:IsShown(), 'the original grouped path hides the offered incentive')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
const MAP_HIGHLIGHT_SETUP: &str = r#"
    local function region(left, top, right, bottom, file)
        return { left = left, right = right, top = top, bottom = bottom, fileDataID = file,
            texturePercentageX = 1, texturePercentageY = 1, textureX = right - left,
            textureY = bottom - top, scrollChildX = left, scrollChildY = top }
    end
    ToggleWorldMap()
    assert(WorldMapFrame:IsVisible(), 'original world map is visible')
    -- Retail 70783 UiMapLink rows 4 and 5, unphased UiMapArt rows 199 and 179.
    A_Admin.SetMapHighlights(948, {
        region(.18552899361, .56886202097, .54480999708, .92814397812, 462279),
        region(.02485029958, .3982039988, .27435100079, .64770501852, 462280),
    })
    -- UiMapLink rows 129 and 133 have identical bounds and the same file override.
    A_Admin.SetMapHighlights(1550, {
        region(.0700000003, .01999999955, .37999999523, .30000001192, 3847734),
        region(.0700000003, .01999999955, .37999999523, .30000001192, 3847734),
    })
"#;

#[cfg(feature = "client-retail")]
fn point_at_world_map(env: &WowLuaEnv, x: f64, y: f64) {
    env.exec(&format!(
        r#"
        local scroll = WorldMapFrame.ScrollContainer
        local child = scroll.Child
        local scale = WorldMapFrame:GetEffectiveScale() * scroll:GetCanvasScale()
        local cursorX = (child:GetLeft() + child:GetWidth() * {x}) * scale
        local cursorY = (child:GetTop() - child:GetHeight() * {y}) * scale
        A_Admin.SetMousePosition(cursorX, select(2, GetPhysicalScreenSize()) - cursorY)
        local normalizedX, normalizedY = WorldMapFrame:GetNormalizedCursorPosition()
        assert(math.abs(normalizedX - {x}) < .01 and math.abs(normalizedY - {y}) < .01,
            'pointer is inside the expected map region')
    "#
    ))
    .unwrap();
    env.fire_on_update(0.016).unwrap();
}

#[cfg(feature = "client-retail")]
fn assert_world_map_highlight(env: &WowLuaEnv, file: u32) {
    env.exec(&format!(
        r#"
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('MapHighlightPinTemplate')())
        local texture = pin.HighlightTexture
        if {file} == 0 then
            assert(not texture:IsShown(), 'no highlight outside the supplied regions')
        else
            assert(texture:IsVisible() and texture:GetTexture() == {file},
                'original pin shows region file {file}; got ' .. tostring(texture:GetTexture()))
        end
    "#
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_world_map_highlight_changes_with_pointer_region(env: &WowLuaEnv) {
    env.exec(MAP_HIGHLIGHT_SETUP).unwrap();
    env.exec("C_Map.OpenWorldMap(948); assert(WorldMapFrame:GetMapID() == 948)").unwrap();
    for (x, y, file) in [(0.23, 0.6, 462280), (0.4, 0.75, 462279), (0.7, 0.5, 0)] {
        point_at_world_map(env, x, y);
        assert_world_map_highlight(env, file);
    }
    env.exec("assert(select('#', C_Map.GetMapHighlightInfoAtPosition(948, .7, .5)) == 0)").unwrap();
    env.exec("C_Map.OpenWorldMap(1550); assert(WorldMapFrame:GetMapID() == 1550)").unwrap();
    point_at_world_map(env, 0.23, 0.20);
    assert_world_map_highlight(env, 3847734);
    env.exec("A_Admin.SetMousePosition(0, 0)").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_world_map_highlight(env, 0);
}
}

#[cfg(feature = "client-retail")]
fn load_original(env: &WowLuaEnv, name: &str) {
    use sha2::{Digest, Sha256};
    let path = wow_ui_sim::client_profile::blizzard_ui_addons_dir().join(name);
    let source = std::fs::read_to_string(&path).expect("SETUP: original cached consumer");
    let pins: serde_json::Value =
        serde_json::from_str(include_str!("retail_namespace_consumers.json")).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(source.as_bytes())),
        pins[name].as_str().unwrap(),
        "SETUP: cached consumer changed: {}",
        path.display()
    );
    env.loader_env()
        .exec(&source)
        .expect("original complete chunk");
}

/// e35289a6a1 and c1b07efb79 retired the modern-profile EventRegistry,
/// CallbackRegistry and StaticPopupDialogs copies, so the cached consumers run
/// after their original owner addons.
#[cfg(feature = "client-retail")]
fn consumer_env() -> WowLuaEnv {
    consumer_env_after(&["Blizzard_SharedXMLBase"])
}

#[cfg(feature = "client-retail")]
fn consumer_env_after(owner_roots: &[&str]) -> WowLuaEnv {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    load_blizzard_addon_closure_into_env(&env, &ui, owner_roots, &[]);
    env.exec("NamespaceErrors = {}; seterrorhandler(function(e) NamespaceErrors[#NamespaceErrors+1] = tostring(e) end)").unwrap();
    env
}

#[cfg(feature = "client-retail")]
fn assert_no_errors(env: &WowLuaEnv) {
    env.exec(r"assert(#NamespaceErrors == 0, table.concat(NamespaceErrors, '\n'))")
        .unwrap();
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "{:?}",
        env.state().borrow().lua_errors
    );
}

#[test]
fn namespace_documented_profile_surface() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = WowLuaEnv::new().unwrap();
    let session = ACTIVE != ClientProfile::Wrath;
    let modern = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    let callings = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let modeled_quest = cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    ));
    let modeled_lobby = modeled_quest;
    let lobby_enter_queue = modeled_lobby;
    let source = PROFILE_SURFACE
        .replace("{session}", &session.to_string())
        .replace("{modern}", &modern.to_string())
        .replace("{callings}", &callings.to_string())
        .replace("{modeled_quest}", &modeled_quest.to_string())
        .replace("{modeled_lobby}", &modeled_lobby.to_string())
        .replace("{lobby_enter_queue}", &lobby_enter_queue.to_string());
    env.exec(&source).unwrap();
}

const PROFILE_SURFACE: &str = r#"
        assert((rawget(_G, 'C_QuestSession') ~= nil) == {session})
        assert((rawget(_G, 'C_LobbyMatchmakerInfo') ~= nil) == {session})
        assert((rawget(_G, 'C_FrameManager') ~= nil) == {modern})
        assert((rawget(_G, 'C_CovenantCallings') ~= nil) == {callings})
        assert((rawget(_G, 'C_ClientScene') ~= nil) == {session})
        if C_ClientScene then
            assert((rawget(C_ClientScene, 'IsSceneTypeActive') ~= nil) == {modern})
        end
        if C_LobbyMatchmakerInfo then
            assert(C_LobbyMatchmakerInfo.IsInQueue() == false)
            assert((rawget(C_LobbyMatchmakerInfo, 'GetQueueFromMainlineEnabled') ~= nil) == {modern})
            if {modern} then assert(C_LobbyMatchmakerInfo.GetQueueFromMainlineEnabled() == false) end
            -- VERIFIED (r88h310 answer:9-10): EnterQueue registered on Retail and Forever;
            -- observable effect UNKNOWN (answer:62,69), no membership implied here.
            assert((rawget(C_LobbyMatchmakerInfo, 'EnterQueue') ~= nil) == {lobby_enter_queue})
            assert((rawget(C_LobbyMatchmakerInfo, 'AbandonQueue') ~= nil) == {modeled_lobby})
            assert((rawget(C_LobbyMatchmakerInfo, 'RespondToQueuePop') ~= nil) == {modeled_lobby})
            assert(C_LobbyMatchmakerInfo.NotARealMethod == nil)
        end
        if C_QuestSession then
            assert(C_QuestSession.CanStart() == false and C_QuestSession.CanStop() == false)
            assert(C_QuestSession.Exists() == false and C_QuestSession.HasJoined() == false)
            assert(C_QuestSession.HasPendingCommand() == false)
            assert(select('#', C_QuestSession.GetSessionBeginDetails()) == 1)
            assert(C_QuestSession.GetSessionBeginDetails() == nil)
            assert(C_QuestSession.GetSuperTrackedQuest() == nil)
            assert(C_QuestSession.GetPendingCommand() == 0)
            assert(C_QuestSession.GetAvailableSessionCommand() == 0)
            local level = {modeled_quest} and UnitLevel('player') or 0
            assert(C_QuestSession.GetProposedMaxLevelForSession() == level)
            assert((C_QuestSession.RequestSessionStart ~= nil) == {modeled_quest})
            assert((C_QuestSession.SendSessionBeginResponse ~= nil) == {modeled_quest})
            assert(C_QuestSession.SetQuestIsSuperTracked == nil)
        end
        assert(rawget(_G, 'C_KEY_TEXT') == nil)
"#;

// Consumer-inferred popup signature; no cached API declaration establishes native popup behavior.
#[cfg(feature = "client-retail")]
#[test]
fn original_retail_boost_tutorial_initialization_tracks_popup_eligibility() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _| {
        env.exec(
            r#"
            A_Admin.SetBoostControlPopupEligible(false)
            assert(C_AddOns.LoadAddOn('Blizzard_BoostTutorial'))
            local popup = assert(NPE_TutorialKeyboardMouseFrame_Frame)
            assert(MainMenuMicroButton_AreAlertsEnabled() == false)
            assert(C_CharacterServicesPublic.ShouldSeeControlPopup() == false)
            assert(not popup:IsShown())
            assert(next(BoostTutorial.spellQueue) == nil)
            A_Admin.SetBoostControlPopupEligible(true)
            BoostTutorial:Init()
            assert(popup:IsShown())
            popup:Hide()
            A_Admin.SetBoostControlPopupEligible(false)
            BoostTutorial:Init()
            assert(not popup:IsShown())
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_forever_boost_tutorial_tracks_popup_eligibility() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _| {
        env.exec(
            r#"
            A_Admin.SetBoostControlPopupEligible(false)
            assert(C_AddOns.LoadAddOn('Blizzard_BoostTutorial'))
            local popup = assert(NPE_TutorialKeyboardMouseFrame_Frame)
            assert(not popup:IsShown())
            A_Admin.SetBoostControlPopupEligible(true)
            BoostTutorial:Init()
            assert(popup:IsShown())
            popup:Hide()
            A_Admin.SetBoostControlPopupEligible(false)
            BoostTutorial:Init()
            assert(not popup:IsShown())
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_quest_session_start_prompt_stays_hidden() {
    let env = consumer_env();
    load_original(&env, "Blizzard_FrameXML/QuestSession.lua");
    env.exec(
        r#"
        local dialog = CreateFrame('Frame')
        Mixin(dialog, QuestSessionStartDialogMixin)
        dialog:Hide()
        local manager = CreateFrame('Frame')
        Mixin(manager, QuestSessionManagerMixin)
        manager.StartDialog = dialog
        manager.SessionManagementDialogs = {dialog}
        QuestSessionManager = manager
        manager:CheckShowSessionStartPrompt()
        assert(not dialog:IsShown())
        assert(manager:GetSystemSessionCommand() == Enum.QuestSessionCommand.None)
        assert(not manager:ShouldSessionManagementUIBeVisible())
    "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_client_scene_onload_keeps_mode_inactive() {
    let env = consumer_env();
    load_original(&env, "Blizzard_UIModes/Blizzard_UIModeManager.lua");
    load_original(&env, "Blizzard_UIModes/Blizzard_UIModeUtil.lua");
    load_original(
        &env,
        "Blizzard_ClientSceneVisManager/Blizzard_ClientSceneVisManager.lua",
    );
    env.exec(
        r#"
        local manager = CreateFrame('Frame')
        Mixin(manager, ClientSceneVisManagerMixin)
        manager:OnLoad()
        assert(manager:IsEventRegistered('CLIENT_SCENE_OPENED'))
        assert(manager:IsEventRegistered('CLIENT_SCENE_CLOSED'))
        assert(UIModeUtil.IsModeActive('ClientScene') == false)
        manager:OnEvent('CLIENT_SCENE_CLOSED')
        assert(UIModeUtil.IsModeActive('ClientScene') == false)
    "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_frame_manager_applies_visibility_on_registration_and_refresh() {
    let env = consumer_env();
    load_original(&env, "Blizzard_UIFrameManager/Blizzard_UIFrameManager.lua");
    env.exec(r#"
        local manager = CreateFrame('Frame')
        Mixin(manager, UIFrameManagerMixin)
        manager:OnLoad()
        UIFrameManager = manager
        assert(Enum.UIFrameType.JailersTowerBuffs == 0)
        assert(Enum.UIFrameType.InterruptTutorial == 1)
        local tested = 0
        for _, frameType in ipairs({Enum.UIFrameType.JailersTowerBuffs, Enum.UIFrameType.InterruptTutorial}) do
            local frame = CreateFrame('Frame')
            Mixin(frame, UIFrameManager_ManagedFrameMixin)
            frame.frameType = frameType
            frame:Show()
            frame:OnLoad()
            assert(manager.registeredFrames[frame])
            assert(not frame:IsShown())
            manager:OnEvent('FRAME_MANAGER_UPDATE_FRAME', frameType, true)
            assert(frame:IsShown())
            manager:OnEvent('FRAME_MANAGER_UPDATE_ALL')
            assert(not frame:IsShown())
            tested = tested + 1
        end
        assert(tested == 2)
    "#).unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_interrupt_tutorial_refreshes_from_supplied_frame_visibility(env: &WowLuaEnv) {
    env.exec(r#"
        local panel = assert(RPETutorialInterrupt_Frame, 'original tutorial frame did not load')
        assert(UIFrameManager.registeredFrames[panel], 'original manager did not register the frame')
        assert(not panel:IsShown(), 'unsupplied tutorial remains hidden')
    "#).unwrap();
    for (scenario, expected) in [("true", true), ("false", false)] {
        env.exec(&format!(
            "A_Admin.SetManagedFrameVisibility(Enum.UIFrameType.InterruptTutorial, {scenario})"
        ))
        .unwrap();
        env.fire_event("FRAME_MANAGER_UPDATE_ALL").unwrap();
        let shown: bool = env.eval("return RPETutorialInterrupt_Frame:IsShown()").unwrap();
        assert_eq!(shown, expected, "original manager refresh with {scenario}");
    }
    let state = env.state().borrow();
    assert!(state.lua_errors.is_empty(), "{:?}", state.lua_errors);
}
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_lfd_update_reaches_role_warning_not_lobby_block() {
    let env = consumer_env_after(&["Blizzard_StaticPopup_Game"]);
    load_original(&env, "Blizzard_GroupFinder/Shared/LFGFrame.lua");
    load_original(&env, "Blizzard_GroupFinder/Mainline/LFDFrame.lua");
    env.exec(
        r#"
        assert(not C_PlayerInfo.IsPlayerNPERestricted(), 'SETUP: non-NPE character')
        FIND_A_GROUP = 'Find a fixture group'
        INSTANCE_ROLE_WARNING_TITLE = 'Fixture role warning'
        LFDQueueFrameFindGroupButton = CreateFrame('Button')
        LFDQueueFrameFindGroupButton:SetFontString(LFDQueueFrameFindGroupButton:CreateFontString())
        LFDQueueFrameRoleButtonTank = {checkButton = CreateFrame('CheckButton')}
        LFDQueueFrameRoleButtonHealer = {checkButton = CreateFrame('CheckButton')}
        LFDQueueFrameRoleButtonDPS = {checkButton = CreateFrame('CheckButton')}
        LFDQueueFrameRoleButtonTank.checkButton:SetChecked(false)
        LFDQueueFrameRoleButtonHealer.checkButton:SetChecked(false)
        LFDQueueFrameRoleButtonDPS.checkButton:SetChecked(false)
        LFDQueueFrameFindGroupButton_Update()
        assert(not LFDQueueFrameFindGroupButton:IsEnabled())
        assert(LFDQueueFrameFindGroupButton.tooltip == INSTANCE_ROLE_WARNING_TITLE)
        assert(LFDQueueFrameFindGroupButton:GetText() == FIND_A_GROUP)
    "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
#[test]
fn original_retail_callings_request_completes_with_empty_payload() {
    let env = consumer_env();
    load_original(&env, "Blizzard_ObjectAPI/Mainline/CovenantCalling.lua");
    env.exec(
        r#"
        local receiver = CreateFrame('Frame')
        local events = 0
        receiver:RegisterEvent('COVENANT_CALLINGS_UPDATED')
        receiver:SetScript('OnEvent', function(_, event, callings)
            assert(event == 'COVENANT_CALLINGS_UPDATED')
            assert(type(callings) == 'table' and next(callings) == nil)
            events = events + 1
        end)
        CovenantCalling_CheckCallings()
        assert(events == 1)
        assert(CovenantCalling_AreCallingsUnlocked() == false)
        assert(CovenantCalling_GetCompletedCount() == 0)
        assert(CovenantCalling_GetAvailableCount() == 0)
        CovenantCalling_CheckCallings()
        assert(events == 1, 'original one-second request throttle')
    "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
#[test]
fn selected_callings_updater_reads_supplied_unlock_state() {
    let env = consumer_env();
    load_original(&env, "Blizzard_ObjectAPI/Mainline/CovenantCalling.lua");
    env.exec(
        r#"
        A_Admin.SetCallingsUnlocked(false)
        C_CovenantCallings.RequestCallings()
        assert(CovenantCalling_AreCallingsUnlocked() == false)
        assert(CovenantCalling_GetCompletedCount() == 0)
        A_Admin.SetCallingsUnlocked(true)
        C_CovenantCallings.RequestCallings()
        assert(CovenantCalling_AreCallingsUnlocked() == true)
        assert(CovenantCalling_GetCompletedCount() == Constants.Callings.MaxCallings)
        A_Admin.SetCallingsUnlocked(false)
        C_CovenantCallings.RequestCallings()
        assert(CovenantCalling_GetCompletedCount() == 0)
    "#,
    )
    .unwrap();
    assert_no_errors(&env);
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_callings_updater_reads_supplied_bounty_rows(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetManualClock(1000)
        A_Admin.SetCallingsUnlocked(true)
        local function check(rows, count)
            A_Admin.SetCovenantCallings(rows)
            A_Admin.AdvanceTime(2)
            CovenantCalling_CheckCallings()
            assert(CovenantCalling_GetAvailableCount()==count)
            assert(CovenantCalling_GetCompletedCount()==Constants.Callings.MaxCallings-count)
        end
        check('[{"questID":60101,"factionID":2407,"icon":134400,"numObjectives":1}]',1)
        check('[{"questID":60101,"factionID":2407,"icon":134400,"numObjectives":1},{"questID":60102,"factionID":2410,"icon":134401,"numObjectives":2}]',2)
        check('[]',0)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_quest_session_panel_switches_commands(env: &WowLuaEnv) {
    env.exec(r#"
        SetCVar('questLogOpen', 1)
        C_Map.OpenWorldMap(2248)
        assert(QuestMapFrame:IsVisible(), 'original quest-log panel is visible')
        local controls = QuestMapFrame.QuestSessionManagement
        assert(not controls:IsShown(), 'empty quest session hides the controls')
        A_Admin.SetQuestSession('eligible')
        A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
        assert(controls:IsVisible() and controls.ExecuteSessionCommand:IsVisible(), 'eligible party can start')
        assert(controls.CommandText:GetText() == QUEST_SESSION_START_SESSION)
        A_Admin.SetQuestSession('waiting', Enum.QuestSessionCommand.Start)
        A_Admin.FireEvent('QUEST_SESSION_CREATED')
        assert(controls.HelpText:GetText() == QUEST_SESSION_HELP_TEXT_WAITING, 'pending command takes precedence')
        A_Admin.SetQuestSession('member')
        A_Admin.FireEvent('QUEST_SESSION_JOINED')
        assert(controls:IsVisible() and controls.SessionActiveFrame:IsVisible(), 'joined member sees active session')
        assert(not controls.ExecuteSessionCommand:IsShown())
        assert(controls.CommandText:GetText() == QUEST_SESSION_SESSION_ACTIVE)
        A_Admin.SetQuestSession('none')
        A_Admin.FireEvent('QUEST_SESSION_LEFT')
        assert(not controls:IsShown(), 'leaving session removes the controls')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_quest_log_rebuilds_supplied_campaign_headers(env: &WowLuaEnv) {
    env.exec(r#"
        local function shownTitle(title)
            for row in QuestScrollFrame.campaignHeaderMinimalFramePool:EnumerateActive() do
                if row:IsVisible() and row.Text:GetText() == title then return true end
            end
            return false
        end
        A_Admin.SetQuestCampaignHeaders('[{"id":91001,"name":"Lantern Road"}]')
        SetCVar('questLogOpen', 1)
        C_Map.OpenWorldMap(2248)
        assert(QuestMapFrame:IsVisible(), 'original quest log is visible')
        assert(shownTitle('Lantern Road'), 'first OnShow projects the supplied campaign')
        A_Admin.SetQuestCampaignHeaders('[{"id":91002,"name":"Harbor Watch"}]')
        assert(not shownTitle('Harbor Watch'), 'staging does not publish a header')
        C_QuestLog.UpdateCampaignHeaders()
        assert(shownTitle('Harbor Watch') and not shownTitle('Lantern Road'), 'refresh replaces the visible header')
        A_Admin.SetQuestCampaignHeaders('[]')
        C_QuestLog.UpdateCampaignHeaders()
        assert(not shownTitle('Harbor Watch'), 'empty snapshot removes the old header')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
const SHEATHE_DROPDOWN: &str = r#"
    A_Admin.SetTransmogAvailability(true)
    local api = C_TransmogOutfitInfo
    local outfitName = 'Sheathe Test Outfit'
    api.AddNewOutfit(outfitName, 135771)
    api.ChangeViewedOutfit(assert(api.GetOutfitInfoByName(outfitName)).outfitID)
    local slots = Enum.TransmogOutfitSlot
    local mainHand = slots.WeaponMainHand
    local appearance, illusion = Enum.TransmogType.Appearance, Enum.TransmogType.Illusion
    local equipped, assigned = Enum.TransmogOutfitDisplayType.Equipped, Enum.TransmogOutfitDisplayType.Assigned
    for _, slot in ipairs({slots.WeaponMainHand, slots.WeaponOffHand, slots.WeaponRanged}) do
        for _, option in ipairs(api.GetWeaponOptionsForSlot(slot)) do
            for _, kind in ipairs({appearance, illusion}) do
                api.SetPendingTransmog(slot, kind, option.weaponOption, Constants.Transmog.NoTransmogID, equipped)
            end
        end
    end
    api.CommitAndApplyAllPending(false)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Transmogrifier)
    assert(TransmogFrame:IsVisible(), 'original transmogrifier is visible')
    local preview = TransmogFrame.CharacterPreview
    local dropdown = TransmogFrame.WardrobeCollection.TabContent.ItemsFrame.WeaponSheatheDropdown
    local category = Enum.TransmogOutfitSlotOptionSheatheCategory
    for _, item in ipairs({{id = 910101, other = category.Back}, {id = 910102, other = category.Side}}) do
        A_Admin.AddTransmogAppearance(item.id, Enum.TransmogCollectionType.TwoHAxe, 49623)
        local json = ('[{"sheatheCategory":%d,"categoryName":"Default"},{"sheatheCategory":%d,"categoryName":"Alternate"}]')
            :format(category.Default, item.other)
        A_Admin.SetTransmogSheatheCategories(item.id, json)
    end
    for _, slot in ipairs({preview.BottomSlots:GetChildren()}) do
        local data = slot.slotData
        if data and data.transmogLocation:GetSlot() == mainHand and data.transmogLocation:IsAppearance() then slot:Click() end
    end
    local data = assert(preview.selectedSlotData, 'weapon slot is selected')
    assert(data.transmogLocation:GetSlot() == mainHand)
    local option = data.currentWeaponOptionInfo.weaponOption
    assert(not dropdown:IsShown(), 'no host appearance options yet')
    local function check(id, choice)
        C_TransmogOutfitInfo.SetPendingTransmog(mainHand, appearance, option, id, assigned)
        assert(dropdown:IsVisible(), 'distinct catalog choices show the weapon dropdown: '..id)
        assert(C_TransmogOutfitInfo.GetAllTransmogOutfitOptionSheatheCategoryInfo(id)[2].sheatheCategory == choice)
        C_TransmogOutfitInfo.SetPendingTransmogSheatheCategory(mainHand, option, choice)
        C_TransmogOutfitInfo.RevertPendingTransmog(mainHand, illusion, option)
        assert(C_TransmogOutfitInfo.GetViewedOutfitSlotInfo(mainHand, appearance, option).sheatheCategory == choice)
        C_TransmogOutfitInfo.RevertPendingTransmog(mainHand, appearance, option)
        assert(not dropdown:IsShown(), 'reverting the appearance removes the pending choices')
    end
    check(910101, category.Back)
    check(910102, category.Side)
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_transmog_dropdown_reads_two_weapon_sheathe_catalogs(env: &WowLuaEnv) {
    env.exec(SHEATHE_DROPDOWN).unwrap();
}
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_session_initiator(env: &WowLuaEnv) {
    env.exec(
        r#"
        local dialog = CreateFrame('Frame')
        dialog:SetSize(200, 100)
        Mixin(dialog, QuestSessionStartDialogMixin)
        local button = CreateFrame('Button', nil, dialog)
        dialog.SetButtonsEnabled = function(_, enabled) button:SetEnabled(enabled) end
        A_Admin.SetQuestSessionBeginDetails('Other player', 'Player-1-00001234')
        dialog:CheckButtonEnabledState()
        assert(button:IsEnabled())
        A_Admin.SetQuestSessionBeginDetails(UnitName('player'), UnitGUID('player'))
        dialog:CheckButtonEnabledState()
        assert(not button:IsEnabled())
        A_Admin.SetQuestSessionBeginDetails(nil)
        dialog:CheckButtonEnabledState()
        assert(button:IsEnabled())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_quest_session_response_buttons_follow_initiator(env: &WowLuaEnv) {
    check_session_initiator(env);
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_quest_session_response_buttons_follow_initiator() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(&[], &[], |env, _| {
        check_session_initiator(env);
    });
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn check_language_eligibility(env: &WowLuaEnv) {
    env.exec(
        r#"
        local editBox = DEFAULT_CHAT_FRAME.editBox
        local name, id = GetDefaultLanguage()
        local otherName, otherID = 'Orcish', 1
        if id == otherID then otherName, otherID = 'Common', 7 end
        A_Admin.SetChatLanguageEligibility(otherID, true)
        editBox:SetGameLanguage(otherName, otherID)
        ChatFrameMenuButtonMixin:ValidateSelectedLanguage()
        assert(editBox.languageID == otherID)
        A_Admin.SetChatLanguageEligibility(otherID, false)
        ChatFrameMenuButtonMixin:ValidateSelectedLanguage()
        assert(editBox.languageID == id and editBox.language == name)
        A_Admin.SetChatLanguageEligibility(otherID, nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_chat_language_selection_tracks_observed_eligibility(env: &WowLuaEnv) {
    check_language_eligibility(env);
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_chat_language_selection_tracks_observed_eligibility() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(&[], &[], |env, _| {
        check_language_eligibility(env);
    });
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_party_invite_commands(env: &WowLuaEnv) {
    env.exec(r#"
        for _, name in ipairs({'Alpha-Realm', 'Beta-Realm'}) do
            OnInviteToPartyConfirmation(name, false, false)
            local kind, target = A_Admin.GetOutgoingPartyInvite()
            assert(kind == 'invite' and target == name)
            UnitPopupSharedUtil.TryInvite({}, 'REQUEST_INVITE', name)
            kind, target = A_Admin.GetOutgoingPartyInvite()
            assert(kind == 'request' and target == name)
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_quest_session_invite_confirmations(env: &WowLuaEnv) {
    env.exec(r#"
        for i, name in ipairs({'Alpha-Realm', 'Beta-Realm'}) do
            local guid = 'Player-1-0000000'..i
            QuestSessionManager:CheckShowInviteTravelPassConfirmation(name, guid, false, false)
            local kind, target, actual = A_Admin.GetOutgoingPartyInvite()
            assert(kind == 'travel' and target == name and actual == guid)
            QuestSessionManager:CheckShowRequestInviteConfirmation(name, 0, false, i == 1, false, i == 2)
            local kind, target, _, tank, healer, dps = A_Admin.GetOutgoingPartyInvite()
            assert(kind == 'confirmRequest' and target == name)
            assert(tank == (i == 1) and healer == false and dps == (i == 2))
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_quest_session_begin_response(env: &WowLuaEnv) {
    env.exec(r#"
        local dialog = QuestSessionManager.StartDialog
        for _, accept in ipairs({true, false}) do
            A_Admin.SetQuestSession('waiting')
            A_Admin.SetQuestSessionBeginDetails('Other player', 'Player-1-00001234')
            dialog:SetButtonsEnabled(true)
            dialog:SendSessionResponse(accept)
            assert(A_Admin.GetQuestSessionBeginResponse() == accept)
            assert(C_QuestSession.Exists() and not C_QuestSession.HasJoined())
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
#[test]
fn original_lobby_queue_status_and_response_follow_snapshots() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(LOBBY_QUEUE_CONSUMER).unwrap();
}

#[cfg(feature = "client-retail")]
const LOBBY_QUEUE_CONSUMER: &str = r#"
assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))
assert(C_AddOns.LoadAddOn('Blizzard_QueueStatusFrame'))
local states = Enum.PlunderstormQueueState
local playlist = Enum.PartyPlaylistEntry
local entry = CreateFrame('Frame', nil, UIParent, 'QueueStatusEntryTemplate')
local popup = PlunderstormFramePopup
A_Admin.SetManualClock(300)
A_Admin.SetMainlineLobbyQueueEnabled(true)
local abandoned
local observer = CreateFrame('Frame')
observer:RegisterEvent('LOBBY_MATCHMAKER_QUEUE_ABANDONED')
observer:SetScript('OnEvent', function()
    abandoned = {C_LobbyMatchmakerInfo.IsInQueue(), C_LobbyMatchmakerInfo.GetCurrQueueState(), C_LobbyMatchmakerInfo.GetQueueStartTime(), A_Admin.GetMainlineLobbyQueueResponse()}
end)
for _, row in ipairs({
    {playlist.SoloGameMode, FRONT_END_LOBBY_SOLOS, states.Proposed, QUEUED_STATUS_PROPOSAL, 30, true},
    {playlist.DuoGameMode, FRONT_END_LOBBY_DUOS, states.Suspended, QUEUED_STATUS_SUSPENDED, 120, false},
}) do
    A_Admin.SetMainlineLobbyQueueDetails(row[1], row[3], row[5], true)
    popup:ShowPopup()
    assert(popup.QueueTypeText:GetText() == row[2])
    QueueStatusEntry_SetUpPlunderstorm(entry, row[1])
    assert(entry.Status:GetText() == row[4] and entry.queuedTime == row[5])
    A_Admin.SetMainlineLobbyQueueDetails(row[1], states.Proposed, row[5], true)
    abandoned = nil
    if row[6] then popup.AcceptButton:Click() else popup.DeclineButton:Click() end
    assert(A_Admin.GetMainlineLobbyQueueResponse() == row[6])
    if row[6] then
        assert(C_LobbyMatchmakerInfo.IsInQueue() and abandoned == nil)
    else
        assert(abandoned[1] == false and abandoned[2] == states.None and abandoned[3] == 0 and abandoned[4] == nil)
    end
    A_Admin.SetMainlineLobbyQueueDetails(row[1], row[3], row[5], true)
    local leave
    local description = {CreateTitle = function() end, CreateButton = function(_, _, callback) leave = callback end}
    QueueStatusDropdown_AddPlunderstormButtons(description)
    leave()
    assert(not C_LobbyMatchmakerInfo.IsInQueue() and C_LobbyMatchmakerInfo.GetCurrQueueState() == states.None)
    assert(C_LobbyMatchmakerInfo.GetQueueStartTime() == row[5] and C_LobbyMatchmakerInfo.GetCurrQueuePlaylistEntry() == row[1])
end
A_Admin.SetMainlineLobbyQueueDetails(playlist.DuoGameMode, states.Suspended, 15, false)
assert(not C_LobbyMatchmakerInfo.IsInQueue() and C_LobbyMatchmakerInfo.GetCurrQueueState() == states.Suspended)
"#;
