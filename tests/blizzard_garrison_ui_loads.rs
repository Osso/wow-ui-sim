#![cfg(any(feature = "client-retail", feature = "client-ptr"))]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;
use wow_ui_sim::toc::TocFile;

#[cfg(feature = "client-retail")]
#[path = "common/prefork_full_ui_preload.rs"]
mod garrison_preload;

#[cfg(feature = "client-retail")]
const REPORT_MISSIONS: &str = r#"
    local followerType = Enum.GarrisonFollowerType.FollowerType_6_0_GarrisonFollower
    local function mission(id, progress)
        return {missionID=id, name='Supplied mission '..id, followerTypeID=followerType,
            level=80, durationSeconds=3600, duration='1 hour', timeLeft='30 min',
            xp=100, canBeCompleted=false, rewards={}, inProgress=progress, completed=false}
    end
    local boatType = Enum.GarrisonFollowerType.FollowerType_6_0_Boat
    A_Admin.SetGarrisonHasShipyard(false)
    A_Admin.SetGarrisonFollowerCount(boatType, 0)
    A_Admin.SetGarrisonInvasionAvailable(false)
    A_Admin.SetGarrisonFollowerAbilityCounter(followerType, 5, 134414, false)
    A_Admin.SetGarrisonMissions({mission(900001,true),mission(900002,false),mission(900003,false)})
    ShowGarrisonLandingPage(Enum.GarrisonType.Type_6_0_Garrison)
    local report = GarrisonLandingPage.Report
    assert(report:IsVisible(), 'original garrison report must be visible')
    assert(not GarrisonLandingPage.FleetTab:IsShown(), 'no supplied shipyard')
    assert(not GarrisonLandingPage.InvasionBadge:IsShown())
    assert(GarrisonLandingPage.abilityCountersForMechanicTypes[5].icon == 134414)
    assert(report.InProgress.Text:GetText() == GARRISON_LANDING_IN_PROGRESS:format(1))
    assert(report.Available.Text:GetText() == GARRISON_LANDING_AVAILABLE:format(2))
    HideUIPanel(GarrisonLandingPage)
    A_Admin.SetGarrisonHasShipyard(true)
    A_Admin.SetGarrisonFollowerCount(boatType, 2)
    A_Admin.SetGarrisonInvasionAvailable(true)
    A_Admin.SetGarrisonFollowerAbilityCounter(followerType, 5, 135873, true)
    A_Admin.SetGarrisonMissions({mission(900001,false),mission(900002,true),mission(900003,true)})
    ShowGarrisonLandingPage(Enum.GarrisonType.Type_6_0_Garrison)
    assert(GarrisonLandingPage.FleetTab:IsShown(), 'supplied shipyard exposes original fleet tab')
    assert(GarrisonLandingPage.FleetTab:IsEnabled())
    assert(GarrisonLandingPage.InvasionBadge:IsShown())
    assert(GarrisonLandingPage.abilityCountersForMechanicTypes[5].icon == 135873)
    assert(report.InProgress.Text:GetText() == GARRISON_LANDING_IN_PROGRESS:format(2))
    assert(report.Available.Text:GetText() == GARRISON_LANDING_AVAILABLE:format(1))
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_garrison_report_mission_counts_follow_supplied_missions(env: &WowLuaEnv) {
    env.exec(REPORT_MISSIONS).expect("original garrison landing-page mission counts");
}
}

/// The report sends its request in `OnShow` before it registers the event of the answer.
#[cfg(feature = "client-retail")]
const OPEN_REPORT_WITH_ORDERS: &str = r#"
    A_Admin.SetGarrisonArchitectSnapshot([[{
        "level":2,"mapTextureKit":"","townHallX":0,"townHallY":0,
        "sizes":[{"id":1,"name":"S"},{"id":2,"name":"M"},{"id":3,"name":"L"}],
        "buildings":[],"materialUpgradeCost":0,"goldUpgradeCost":0,"canUpgrade":false,
        "ownedBuildings":[{"buildingID":117,"uiTab":1,"plotID":18}]}]])
    local start = GetServerTime() - 5 * 3600 + 30
    A_Admin.AddGarrisonShipment(123, start)
    A_Admin.AddGarrisonShipment(123, start)
    ShowGarrisonLandingPage(Enum.GarrisonType.Type_6_0_Garrison)
    assert(GarrisonLandingPage.Report:IsVisible())
"#;

#[cfg(feature = "client-retail")]
const REPORT_ORDERS: &str = r#"
    local report = GarrisonLandingPage.Report
    assert(report.shipmentsPool:GetNumActive() == 1, 'one building with orders')
    local row = report.shipmentsPool:EnumerateActive()()
    assert(row.Name:GetText() == 'The Forge' and row.plotID == 18)
    assert(row.Count:GetText() == GARRISON_LANDING_SHIPMENT_COUNT:format(1, 2))
    assert(row.BG:IsShown() and not row.Done:IsShown(), 'the second order still runs')
    GarrisonLandingPageReportShipment_OnEnter(row)
    assert(GameTooltip:IsShown() and GameTooltipTextLeft1:GetText() == 'Truesteel Ingot')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn the_original_report_shows_the_work_orders_when_it_opens(env: &WowLuaEnv) {
    // Index 1 of the race table is the Orc: building 117 is the Forge of the Horde.
    env.state().borrow_mut().player.race_index = 1;
    env.exec(OPEN_REPORT_WITH_ORDERS).expect("open the original report");
    env.process_timers().unwrap();
    env.exec(REPORT_ORDERS).expect("the work orders of the original report");
}
}

#[cfg(feature = "client-retail")]
const ARCHITECT_FIXTURE: &str = r#"
    A_Admin.SetGarrisonArchitectSnapshot([[{
        "level":2,"mapTextureKit":"Garr_Map_Shadowmoon2_A","townHallX":0.5,"townHallY":0.5,
        "sizes":[{"id":1,"name":"Fixture Small"},{"id":2,"name":"Fixture Medium"},{"id":3,"name":"Fixture Large"}],
        "buildings":[
            {"buildingID":90001,"sizeID":1,"name":"Fixture Workshop","icon":134414,"description":"Supplied small building","rank":1,"currencyID":824,"currencyQty":30,"goldQty":50,"buildTime":"15 min","needsPlan":false},
            {"buildingID":90002,"sizeID":2,"name":"Fixture Lodge","icon":135873,"description":"Supplied medium building","rank":1,"currencyID":824,"currencyQty":40,"goldQty":60,"buildTime":"25 min","needsPlan":false},
            {"buildingID":26,"sizeID":3,"name":"Fixture Barracks","icon":132341,"description":"Supplied large building","rank":1,"currencyID":824,"currencyQty":70,"goldQty":90,"buildTime":"45 min","needsPlan":false}
        ],"materialUpgradeCost":120,"goldUpgradeCost":250,"canUpgrade":false
    }]])
    ToggleGarrisonBuildingUI()
    local frame = GarrisonBuildingFrame
    local list = frame.BuildingList
    assert(frame:IsVisible(), 'original architect frame must be visible')
    assert(list.Tab1.Text:GetText() == 'Fixture Large' and list.Tab3.Text:GetText() == 'Fixture Small')
    for _, fixture in ipairs({{list.Tab1,'Fixture Barracks',132341,'45 min'}, {list.Tab3,'Fixture Workshop',134414,'15 min'}}) do
        local tab = fixture[1]
        tab:GetScript('OnMouseDown')(tab,'LeftButton')
        local row = list.Buttons[1]
        assert(row:IsVisible() and row.Name:GetText() == fixture[2], 'building option did not follow tab selection')
        assert(row.Icon:GetTexture() == fixture[3])
        row:GetScript('OnMouseDown')(row,'LeftButton')
        assert(frame.InfoBox.Title:GetText() == fixture[2])
        assert(frame.InfoBox.UpgradeCostBar.TimeAmount:GetText() == fixture[4])
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_garrison_architect_displays_supplied_building_categories(env: &WowLuaEnv) {
    env.exec(ARCHITECT_FIXTURE).expect("original garrison architect rows and details");
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn the_original_recruiter_window_shows_the_offered_follower(env: &WowLuaEnv) {
    let before = env.state().borrow().lua_error_records.len();
    env.exec(
        r#"
        A_Admin.OpenGarrisonRecruiter([[{"recruits":[{"garrFollowerID":90,"abilityIDs":[172, 4]}]}]])
        assert(GarrisonRecruitSelectFrame:IsVisible())
        local selection = GarrisonRecruitSelectFrame.FollowerSelection
        assert(selection.Recruit1.Name:GetText() == C_Garrison.GetAvailableRecruits()[1].name)
        assert(selection.Recruit1:IsShown() and not selection.Recruit2:IsShown())"#,
    )
    .expect("original recruiter window");
    let state = env.state().borrow();
    let errors = &state.lua_error_records[before..];
    assert!(errors.is_empty(), "{} errors in the recruiter window", errors.len());
}
}

// The real embedded mission-item tooltip has an initial XML size but its parent
// is hidden until a shipyard mission is actually presented.
#[cfg(feature = "client-retail")]
#[test]
fn hidden_shipyard_tooltip_does_not_run_initial_layout_callback() {
    for (open, panel) in [
        (
            "ShowGarrisonLandingPage(Enum.GarrisonType.Type_6_0_Garrison)",
            "GarrisonLandingPage",
        ),
        ("ToggleGarrisonBuildingUI()", "GarrisonBuildingFrame"),
    ] {
        let env = garrison_preload::load_full_game_ui()
            .expect("full Blizzard UI should load with bootstrap support");
        let before = env.state().borrow().lua_error_records.len();
        env.exec(open).expect("open the original garrison panel");
        env.exec(&format!(
            "assert({panel}:IsVisible()); assert(not GarrisonShipyardMapMissionTooltip:IsVisible())"
        ))
        .expect("the report or architect is visible, shipyard tooltip is not");
        env.fire_on_update(0.016).expect("resolve XML layout");
        let state = env.state().borrow();
        let errors: Vec<_> = state.lua_error_records[before..]
            .iter()
            .filter(|record| record.message.contains("GarrisonShipyardUI.lua"))
            .collect();
        assert!(
            errors.is_empty(),
            "{panel} triggered shipyard callbacks: {errors:?}"
        );
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn shown_shipyard_embedded_item_sizes_original_tooltip() {
    let env = garrison_preload::load_full_game_ui().expect("full Blizzard UI");
    env.exec(
        r#"
        ShowGarrisonLandingPage(Enum.GarrisonType.Type_6_0_Garrison)
        GarrisonMissionListTooltipThreatsFrame:Hide()
        GarrisonShipyardMapMissionTooltip:Show()
        assert(GarrisonShipyardMapMissionTooltip.ItemTooltip:IsVisible())
    "#,
    )
    .expect("show the original existing tooltip without a threats section");
    let resize = |height| {
        env.exec(&format!(
            "GarrisonShipyardMapMissionTooltip.ItemTooltip:SetHeight({height})"
        ))
        .unwrap();
        env.fire_on_update(0.016).unwrap();
        env.eval::<f64>("return GarrisonShipyardMapMissionTooltip:GetHeight()")
            .unwrap()
    };
    let first = resize(170);
    let second = resize(230);
    assert_eq!(
        second - first,
        60.0,
        "original callback must resize the visible parent"
    );
}

fn garrison_ui_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_GarrisonUI")
}

fn garrison_ui_toc() -> PathBuf {
    find_toc_file(&garrison_ui_dir()).expect("Blizzard_GarrisonUI TOC must resolve")
}

fn lod_addon_toc(folder: &str) -> PathBuf {
    let dir = blizzard_ui_dir().join(folder);
    find_toc_file(&dir).unwrap_or_else(|| panic!("{folder} TOC must resolve"))
}

// Keep the original owned fixture for non-retail profiles. Retail cases start
// from the full Game snapshot, then explicitly load these LoD dependencies.
fn load_garrison_dependencies_after_fork(env: &WowLuaEnv) {
    for folder in [
        "Blizzard_MapCanvas",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_GarrisonTemplates",
        "Blizzard_AdventureMap",
    ] {
        let toc = lod_addon_toc(folder);
        load_addon(&env.loader_env(), &toc)
            .unwrap_or_else(|err| panic!("[load {folder}] FAILED: {err}"));
    }
}

fn load_full_game_ui_with_lod_deps() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    wow_ui_sim::xml::register_intrinsic_templates();

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }
    // SETTINGS_LOADED calls NPE_LoadUI, published by this LoD bootstrap at startup.

    let lod_deps = [
        "Blizzard_MapCanvas",
        "Blizzard_SharedMapDataProviders",
        "Blizzard_GarrisonTemplates",
        "Blizzard_AdventureMap",
    ];
    for folder in lod_deps {
        let toc = lod_addon_toc(folder);
        load_addon(&env.loader_env(), &toc)
            .unwrap_or_else(|err| panic!("[load {folder}] FAILED: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn supplied_missions_update_the_real_covenant_mission_list() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("load original Garrison UI");
    let (mission_count, mission_1, mission_2, mission_3, width_1, height_1, width_2, height_2): (
        i64,
        i64,
        i64,
        i64,
        i32,
        i32,
        i32,
        i32,
    ) = env
        .eval(include_str!("fixtures/garrison_mission_lists.lua"))
        .expect("Covenant mission list consumes supplied missions");
    assert!(env.state().borrow().lua_errors.is_empty());
    let mission_ids = (mission_count, mission_1, mission_2, mission_3);
    assert_eq!(mission_ids, (3, 900001, 900003, 900002));
    assert_eq!(
        (width_1, height_1, width_2, height_2),
        (3840, 2560, 1002, 668)
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn covenant_mission_frame_show_hide_show_preserves_supplied_map_and_closes_npc() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("load original Garrison UI");
    env.eval::<()>(include_str!("fixtures/garrison_mission_lists.lua"))
        .expect("original Covenant mission setup succeeds");
    let errors_before = env.state().borrow().lua_errors.len();
    let cycle = run_covenant_mission_show_hide_show(&env);
    let new_errors = &env.state().borrow().lua_errors[errors_before..];

    assert!(!cycle.0, "closing clears at-NPC state");
    assert!(!cycle.1, "the away state remains supplied");
    assert!(cycle.2, "the supplied true state shows the map tab");
    assert!(
        cycle.3 && !cycle.4,
        "map tab hidden={} while ShouldShowMapTab={}",
        cycle.3,
        cycle.4
    );
    assert_eq!((cycle.5, cycle.6), (3840, 2560));
    assert_eq!((cycle.7, cycle.8), (3840, 2560));
    assert!(
        new_errors.is_empty(),
        "Covenant mission Show/Hide/Show added Lua errors:\n{}",
        new_errors.join("\n")
    );
}

#[cfg(feature = "client-retail")]
fn run_covenant_mission_show_hide_show(
    env: &WowLuaEnv,
) -> (bool, bool, bool, bool, bool, i32, i32, i32, i32) {
    env.eval(
        r#"
        CovenantMissionFrame:Hide()
        A_Admin.SetAtGarrisonMissionNPC(true)
        A_Admin.SetShouldShowGarrisonMissionMapTab(true)
        CovenantMissionFrame:Show()
        local shownWidth, shownHeight = CovenantMissionFrame.MapTab:GetCanvas():GetSize()
        local mapShown = CovenantMissionFrame.MapTab:IsShown()
        CovenantMissionFrame:Hide()
        local atNpcAfterClose = C_Garrison.IsAtGarrisonMissionNPC()
        A_Admin.SetAtGarrisonMissionNPC(true)
        A_Admin.SetShouldShowGarrisonMissionMapTab(false)
        CovenantMissionFrame:Show()
        local mapHidden = not CovenantMissionFrame.MapTab:IsShown()
        local mapDecision = C_Garrison.ShouldShowMapTab(
            GarrisonFollowerOptions[CovenantMissionFrame.followerTypeID].garrisonType)
        CovenantMissionFrame:Hide()
        A_Admin.SetShouldShowGarrisonMissionMapTab(true)
        CovenantMissionFrame:Show()
        local awayWidth, awayHeight = CovenantMissionFrame.MapTab:GetCanvas():GetSize()
        return atNpcAfterClose, C_Garrison.IsAtGarrisonMissionNPC(), mapShown, mapHidden,
            mapDecision, shownWidth, shownHeight, awayWidth, awayHeight
        "#,
    )
    .expect("original Covenant mission frame completes Show/Hide/Show")
}

#[cfg(feature = "client-retail")]
#[test]
fn covenant_mission_consumer_uses_supplied_npc_interaction_state() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("load original Garrison UI");
    let npc_states: (bool, bool, bool) = env
        .eval(
            r#"
            local default = CovenantMissionFrame:ShouldShowMissionsAndFollowersTabs()
            A_Admin.SetAtGarrisonMissionNPC(false)
            local away = CovenantMissionFrame:ShouldShowMissionsAndFollowersTabs()
            A_Admin.SetAtGarrisonMissionNPC(true)
            local at = CovenantMissionFrame:ShouldShowMissionsAndFollowersTabs()
            return default, away, at
            "#,
        )
        .expect("original Covenant mission consumer uses supplied NPC interaction state");
    assert_eq!(npc_states, (false, false, true));
}

#[cfg(feature = "client-retail")]
#[test]
fn adventure_map_canvas_uses_supplied_generated_map_layers() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("load original Garrison UI");
    let canvas_sizes: (i32, i32, i32, i32) = env
        .eval(
            r#"
            A_Admin.SetAdventureMapMapID(1550)
            AdventureMapMixin.OnShow(CovenantMissionFrame.MapTab)
            local width1, height1 = CovenantMissionFrame.MapTab:GetCanvas():GetSize()
            A_Admin.SetAdventureMapMapID(1552)
            AdventureMapMixin.OnShow(CovenantMissionFrame.MapTab)
            local width2, height2 = CovenantMissionFrame.MapTab:GetCanvas():GetSize()
            return width1, height1, width2, height2
            "#,
        )
        .expect("original AdventureMap canvas accepts supplied map IDs");
    assert_eq!(canvas_sizes, (3840, 2560, 1002, 668));
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
fn adventures_board_aura_tooltip_applies_original_spacing() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("load original Garrison UI");
    env.exec(
        r#"
        local socket = CreateFrame("Frame", nil, UIParent)
        Mixin(socket, AdventuresSocketMixin)
        socket.activeBuffs, socket.activeDebuffs, socket.activeHealing = {[4] = true}, {}, {}
        local aura = CreateFrame("Frame", nil, socket)
        Mixin(aura, AdventuresBoardAuraContainerMixin)
        local paddingWidth, paddingHeight
        local beforeShowWidth, beforeShowHeight
        hooksecurefunc(GameSmallHeaderTooltip, "SetPadding", function(tip)
            paddingWidth, paddingHeight = tip:GetWidth(), tip:GetHeight()
        end)
        hooksecurefunc(GameSmallHeaderTooltip, "SetCustomLineSpacing", function(tip)
            beforeShowWidth, beforeShowHeight = tip:GetWidth(), tip:GetHeight()
        end)
        aura:OnEnter()
        assert(paddingWidth and beforeShowWidth, "original consumer must invoke both setters")
        assert(beforeShowWidth == paddingWidth and beforeShowHeight == paddingHeight,
            "line spacing must not resize before Show")
        assert(GameSmallHeaderTooltip:IsShown(), "aura hover must show tooltip")
        assert(GameSmallHeaderTooltip:GetOwner() == aura, "aura hover must own tooltip")
        assert(GameSmallHeaderTooltip:GetCustomLineSpacing() == 9, "aura hover must set spacing")
        assert(GameSmallHeaderTooltip:NumLines() == 2, "aura hover must add title and aura")
        "#,
    )
    .unwrap();
}

#[test]
fn blizzard_garrison_ui_resolves_single_toc() {
    let resolved = find_toc_file(&garrison_ui_dir())
        .expect("Blizzard_GarrisonUI directory must contain a discoverable TOC");
    let resolved_name = resolved
        .file_name()
        .expect("resolved TOC must have a filename")
        .to_str()
        .expect("resolved TOC filename must be utf-8");

    assert_eq!(
        resolved_name, "Blizzard_GarrisonUI.toc",
        "Since 12.1.5 Blizzard_GarrisonUI ships a single TOC gated by \
         `## AllowLoadGameType: mainline`; `find_toc_file` resolves it directly"
    );
}

#[test]
fn blizzard_garrison_ui_toc_declares_lod_required_deps_game_only_mainline() {
    let toc = TocFile::from_file(&garrison_ui_toc()).expect("Blizzard_GarrisonUI TOC parse");

    assert!(
        toc.is_load_on_demand(),
        "Blizzard_GarrisonUI declares `## LoadOnDemand: 1` — the full mission/landing/board \
         UI is loaded on demand by the player opening a garrison/mission window via \
         GarrisonLandingPage_Toggle / ShowGarrisonLandingPage / OrderHall_LoadUI etc., \
         NOT eagerly at startup"
    );
    assert!(
        !toc.is_secure_env(),
        "Blizzard_GarrisonUI does not declare `## UseSecureEnvironment` — the mission UI \
         drives only public garrison data + UI state, no protected-action surface"
    );
    assert!(
        toc.saved_variables().is_empty(),
        "Blizzard_GarrisonUI declares no `## SavedVariables` — the addon owns no persistent \
         user state (mission cooldowns + completion are world-server state)"
    );
    assert!(
        !toc.is_game_type_restricted(),
        "Blizzard_GarrisonUI declares `## AllowLoadGameType: mainline` — \
         is_game_type_restricted() must return false because src/toc.rs:299 treats \
         `mainline`/`standard` as the unrestricted retail game type"
    );

    let deps = toc.dependencies();
    assert_eq!(
        deps,
        vec![
            "Blizzard_GarrisonBase".to_string(),
            "Blizzard_GarrisonTemplates".to_string(),
            "Blizzard_AdventureMap".to_string(),
            "Blizzard_Colors".to_string(),
            "Blizzard_HelpPlate".to_string(),
            "Blizzard_FrameXMLUtil".to_string(),
            "Blizzard_GameMenuEsc".to_string(),
        ],
        "Retail 12.1.0.69497 declares seven RequiredDep entries in published order. Got: {:?}",
        deps
    );
}

#[test]
fn blizzard_garrison_ui_toc_declares_mainline_game_type() {
    let toc_text =
        std::fs::read_to_string(garrison_ui_toc()).expect("Blizzard_GarrisonUI TOC should read");
    assert!(
        toc_text.contains("## AllowLoadGameType: mainline"),
        "Blizzard_GarrisonUI must declare `## AllowLoadGameType: mainline` — the \
         garrison/order-hall/covenant systems are retail-only, classic flavors lack \
         the data tables this addon depends on"
    );
}

#[test]
fn blizzard_garrison_ui_toc_lists_thirty_two_family_files_plus_localization() {
    let toc_text =
        std::fs::read_to_string(garrison_ui_toc()).expect("Blizzard_GarrisonUI TOC should read");
    let family_count = toc_text.matches("[Family]\\").count();
    assert_eq!(
        family_count, 32,
        "Retail 12.1.5.70575 enumerates 32 `[Family]\\\\*` entries: the bootstrap Lua, \
         15 Lua/XML pairs, and Localization.lua. Got: {family_count}"
    );
    assert!(
        toc_text.contains("[Family]\\Blizzard_GarrisonUI_Bootstrap.lua [Bootstrap]"),
        "Retail 12.1.5.70575 loads Blizzard_GarrisonUI_Bootstrap.lua before the main UI files"
    );
    assert!(
        toc_text.contains("[Family]\\Localization.lua"),
        "TOC must list Mainline\\Localization.lua — the per-locale l10nTable holds \
         localize() overrides for mission/follower display strings"
    );
    assert!(
        toc_text.contains("[Family]\\Blizzard_GarrisonLandingPage.lua")
            && toc_text.contains("[Family]\\Blizzard_GarrisonLandingPage.xml"),
        "TOC must list both LandingPage .lua + .xml — the entry point that publishes \
         GarrisonLandingPage and GarrisonLandingPageMixin"
    );
    assert!(
        toc_text.contains("[Family]\\Blizzard_CovenantMissionUI.lua")
            && toc_text.contains("[Family]\\Blizzard_CovenantMissionUI.xml"),
        "TOC must list both CovenantMissionUI .lua + .xml — the 9.0 adventure-board \
         entry point that publishes CovenantMissionFrame and CovenantMission mixin"
    );
}

#[test]
fn blizzard_garrison_ui_excluded_from_game_auto_discovery_due_to_lod() {
    let game_addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let in_game = game_addons
        .iter()
        .any(|(name, _)| name == "Blizzard_GarrisonUI");
    assert!(
        !in_game,
        "Blizzard_GarrisonUI declares `## LoadOnDemand: 1` — it must NOT appear in \
         Game-screen auto-discovery (callers like the Garrison MicroMenu button or the \
         GarrisonLandingPage_Toggle entry invoke `LoadAddOn(\"Blizzard_GarrisonUI\")` \
         lazily when the player opens a garrison UI)"
    );

    let login_addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Login);
    let in_login = login_addons
        .iter()
        .any(|(name, _)| name == "Blizzard_GarrisonUI");
    assert!(
        !in_login,
        "Blizzard_GarrisonUI declares `## AllowLoad: game` — combined with LoadOnDemand \
         it must also be absent from Login auto-discovery"
    );
}

/// Permanent 3D-rendering gaps documented in AGENTS.md: Model / ModelScene /
/// PlayerModel / DressUpModel are stub-only because the simulator renders 2D
/// UI exclusively. Errors caused by mission UI driving these APIs (the WoD
/// follower/shipyard model panels, the Shadowlands adventure-board ModelScene,
/// the BFA/Order Hall mission-complete model viewport) are accepted gaps and
/// must NOT cause this test to fail.
fn is_three_d_model_gap(message: &str) -> bool {
    message.contains("SetTargetDistance")
        || message.contains("SetFacingLeft")
        || message.contains("SetFacingRight")
        || message.contains("ModelScene")
        || message.contains("expected number, got nil at argument 1")
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_loads_explicitly_via_load_addon_without_errors(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &garrison_ui_toc())
        .expect("Blizzard_GarrisonUI should load via Rust loader");

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    let garrison_ui_errors: Vec<String> = load_errors
        .iter()
        .filter(|message| {
            let mentions_garrison = message.contains("Garrison")
                || message.contains("OrderHall")
                || message.contains("BFA")
                || message.contains("Covenant")
                || message.contains("Adventures");
            mentions_garrison && !is_three_d_model_gap(message)
        })
        .cloned()
        .collect();
    assert!(
        garrison_ui_errors.is_empty(),
        "Blizzard_GarrisonUI emitted non-3D-model Lua errors during explicit load:\n  {}",
        garrison_ui_errors.join("\n  ")
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_loads_explicitly_via_load_addon_without_errors() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_loads_explicitly_via_load_addon_without_errors::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_is_addon_loaded_returns_true_after_explicit_load(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);

    let before: bool = env
        .eval("return C_AddOns and C_AddOns.IsAddOnLoaded('Blizzard_GarrisonUI') or false")
        .expect("IsAddOnLoaded probe should succeed");
    assert!(
        !before,
        "IsAddOnLoaded should return false BEFORE explicit LoadAddOn — LoadOnDemand \
         keeps Blizzard_GarrisonUI out of auto-discovery"
    );

    load_addon(&env.loader_env(), &garrison_ui_toc())
        .expect("Blizzard_GarrisonUI should load via Rust loader");

    let after: bool = env
        .eval("return C_AddOns and C_AddOns.IsAddOnLoaded('Blizzard_GarrisonUI') or false")
        .expect("IsAddOnLoaded probe should succeed");
    assert!(
        after,
        "C_AddOns.IsAddOnLoaded('Blizzard_GarrisonUI') must return true AFTER explicit \
         LoadAddOn (the loader must register the addon's name + state in the addon-info \
         table that backs IsAddOnLoaded)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_is_addon_loaded_returns_true_after_explicit_load() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_is_addon_loaded_returns_true_after_explicit_load::run(&env);
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_garrison_ui_does_not_publish_snapshot_only_hide_wrappers() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let wrappers_hide_frames: bool = env
        .eval(
            r#"
            local originalHide = HideUIPanel
            local hidden = {}
            HideUIPanel = function(frame) hidden[#hidden + 1] = frame end
            GarrisonMissionFrame = {}
            BFAMissionFrame = {}
            CovenantMissionFrame = {}
            GarrisonShipyardFrame = {}
            HideGarrisonMissionFrames()
            HideGarrisonShipyardFrame()
            HideUIPanel = originalHide
            return #hidden == 4
                and hidden[1] == GarrisonMissionFrame
                and hidden[2] == BFAMissionFrame
                and hidden[3] == CovenantMissionFrame
                and hidden[4] == GarrisonShipyardFrame
            "#,
        )
        .expect("garrison hide wrapper behavior should be queryable");
    assert!(
        wrappers_hide_frames,
        "PTR GarrisonUI bootstrap.lua:40-58 publishes two loaded-addon panel-hide delegates"
    );
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_mission_frame_globals(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let mission_frames: (String, String, String, String, String) = env
        .eval(
            "return type(GarrisonMissionFrame), \
                    type(OrderHallMissionFrame), \
                    type(BFAMissionFrame), \
                    type(CovenantMissionFrame), \
                    type(GarrisonShipyardFrame)",
        )
        .expect("Mission frame probe should succeed");
    assert_eq!(
        mission_frames,
        (
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
        ),
        "Blizzard_GarrisonUI publishes 5 top-level mission-frame globals: \
         GarrisonMissionFrame (WoD garrison-mission UI), OrderHallMissionFrame (Legion \
         class-order-hall mission UI), BFAMissionFrame (BfA War Campaign mission UI), \
         CovenantMissionFrame (Shadowlands adventure-board UI inheriting CallbackRegistryMixin), \
         GarrisonShipyardFrame (WoD 6.2 Shipyard mission UI)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_mission_frame_globals() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_mission_frame_globals::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_landing_page_and_support_frames(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let frames: (String, String, String, String, String) = env
        .eval(
            "return type(GarrisonLandingPage), \
                    type(GarrisonBuildingFrame), \
                    type(GarrisonMonumentFrame), \
                    type(GarrisonCapacitiveDisplayFrame), \
                    type(GarrisonRecruiterFrame)",
        )
        .expect("Landing/support frame probe should succeed");
    assert_eq!(
        frames,
        (
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
        ),
        "Blizzard_GarrisonUI publishes 5 support frames: GarrisonLandingPage (the report \
         summary frame opened from the MicroMenu Garrison button), GarrisonBuildingFrame \
         (WoD garrison building/plot UI), GarrisonMonumentFrame (WoD trophy display, \
         frameStrata=HIGH), GarrisonCapacitiveDisplayFrame (work-order shipment terminal), \
         GarrisonRecruiterFrame (WoD follower-recruit selection popup)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_landing_page_and_support_frames() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_landing_page_and_support_frames::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_mission_mixins(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let mixins: (String, String, String, String, String) = env
        .eval(
            "return type(GarrisonFollowerMission), \
                    type(OrderHallMission), \
                    type(CovenantMission), \
                    type(GarrisonShipyardMission), \
                    type(GarrisonLandingPageMixin)",
        )
        .expect("Mission mixin probe should succeed");
    assert_eq!(
        mixins,
        (
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
        ),
        "Blizzard_GarrisonUI publishes 5 canonical mission/landing mixins as global \
         tables: GarrisonFollowerMission (the WoD garrison + general follower-mission \
         layout mixin chained into all derived frame mixins), OrderHallMission (Legion \
         class-order-hall mission mixin overriding tabs + follower-list visibility), \
         CovenantMission (Shadowlands adventure-board mixin built via \
         CreateFromMixins(CallbackRegistryMixin)), GarrisonShipyardMission (Shipyard \
         mission mixin), GarrisonLandingPageMixin (the report-summary tab/section layout \
         mixin attached to GarrisonLandingPage via mixin=... XML attribute)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_mission_mixins() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_mission_mixins::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_adventures_board_mixins(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let board_mixins: (String, String, String, String, String) = env
        .eval(
            "return type(AdventuresBoardMixin), \
                    type(AdventuresBoardCombatMixin), \
                    type(AdventuresSocketMixin), \
                    type(AdventuresBoardAuraIconMixin), \
                    type(AdventuresBoardAuraContainerMixin)",
        )
        .expect("Adventures board mixin probe should succeed");
    assert_eq!(
        board_mixins,
        (
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
            "table".to_string(),
        ),
        "Blizzard_AdventuresBoard.lua publishes 5 mixin tables driving the 9.0 \
         adventure-board layout: AdventuresBoardMixin (base board layout), \
         AdventuresBoardCombatMixin (CreateFromMixins(AdventuresBoardMixin) — combat \
         overlay during mission execution), AdventuresSocketMixin (per-socket follower \
         placement), AdventuresBoardAuraIconMixin (per-aura icon on a follower puck), \
         AdventuresBoardAuraContainerMixin (the aura-icon row container)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_adventures_board_mixins() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_adventures_board_mixins::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_landing_page_helpers(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let helpers: (bool, bool, bool, bool, bool) = env
        .eval(
            "return type(GarrisonLandingPageTab_OnClick) == 'function', \
                    type(GarrisonLandingPageReport_OnLoad) == 'function', \
                    type(GarrisonLandingPageReport_OnShow) == 'function', \
                    type(GarrisonLandingPageReport_OnEvent) == 'function', \
                    type(GarrisonLandingPageReportShipment_OnEnter) == 'function'",
        )
        .expect("Landing page helper probe should succeed");
    assert_eq!(
        helpers,
        (true, true, true, true, true),
        "Blizzard_GarrisonLandingPage.lua publishes 5 canonical helper functions wired \
         from Blizzard_GarrisonLandingPage.xml Scripts blocks: \
         GarrisonLandingPageTab_OnClick (top of report-tab strip), \
         GarrisonLandingPageReport_OnLoad / OnShow / OnEvent (the report-tab lifecycle \
         drivers), GarrisonLandingPageReportShipment_OnEnter (per-shipment-row tooltip \
         entry point)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_landing_page_helpers() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_landing_page_helpers::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_publishes_building_and_recruiter_helpers(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let helpers: (bool, bool, bool, bool) = env
        .eval(
            "return type(GarrisonBuildingUI_ToggleFrame) == 'function', \
                    type(GarrisonBuildingFrame_OnLoad) == 'function', \
                    type(GarrisonRecruiterFrame_OnLoad) == 'function', \
                    type(GarrisonRecruiterFrame_HireRecruit) == 'function'",
        )
        .expect("Building/recruiter helper probe should succeed");
    assert_eq!(
        helpers,
        (true, true, true, true),
        "Blizzard_GarrisonBuildingUI.lua publishes GarrisonBuildingUI_ToggleFrame (the \
         canonical show/hide entry point invoked by the WoD garrison architect) + \
         GarrisonBuildingFrame_OnLoad (XML lifecycle wired to the building UI root); \
         Blizzard_GarrisonRecruiterUI.lua publishes GarrisonRecruiterFrame_OnLoad + \
         GarrisonRecruiterFrame_HireRecruit (the recruit-confirm action that calls \
         C_Garrison.RecruitFollower)"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_publishes_building_and_recruiter_helpers() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_publishes_building_and_recruiter_helpers::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_landing_page_parents_uiparent_and_is_hidden_by_default(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let landing: (String, bool) = env
        .eval(
            "return GarrisonLandingPage:GetParent():GetName(), \
                    GarrisonLandingPage:IsShown() == false",
        )
        .expect("Landing page probe should succeed");
    assert_eq!(
        landing,
        ("UIParent".to_string(), true),
        "GarrisonLandingPage declares `parent=\"UIParent\" toplevel=\"true\" \
         hidden=\"true\"` in Blizzard_GarrisonLandingPage.xml — the report-summary \
         frame attaches to UIParent so it floats above the world frame, and starts \
         hidden until the player clicks the Garrison MicroMenu button"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_landing_page_parents_uiparent_and_is_hidden_by_default() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_landing_page_parents_uiparent_and_is_hidden_by_default::run(&env);
}

prefork_full_ui_case! {
fn blizzard_garrison_ui_monument_frame_uses_high_strata_on_uiparent(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let monument: (String, String) = env
        .eval(
            "return GarrisonMonumentFrame:GetFrameStrata(), \
                    GarrisonMonumentFrame:GetParent():GetName()",
        )
        .expect("Monument frame probe should succeed");
    assert_eq!(
        monument,
        ("HIGH".to_string(), "UIParent".to_string()),
        "GarrisonMonumentFrame declares `parent=\"UIParent\" frameStrata=\"HIGH\"` in \
         Blizzard_GarrisonMonumentUI.xml — the trophy-display popup rides above the \
         standard mission-UI strata so it overlays the open garrison interior"
    );
}
}

#[cfg(not(feature = "client-retail"))]
#[test]
fn blizzard_garrison_ui_monument_frame_uses_high_strata_on_uiparent() {
    let env = load_full_game_ui_with_lod_deps();
    blizzard_garrison_ui_monument_frame_uses_high_strata_on_uiparent::run(&env);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn mainline_garrison_bootstrap_hide_wrappers_hide_open_frames() {
    let env = load_full_game_ui_with_lod_deps();
    load_addon(&env.loader_env(), &garrison_ui_toc()).expect("Blizzard_GarrisonUI should load");

    let wrappers_targeted_frames: (bool, bool, bool, bool, bool, bool) = env
        .eval(
            "local mission, bfa, covenant, shipyard = {}, {}, {}, {}; \
             GarrisonMissionFrame, BFAMissionFrame, CovenantMissionFrame, GarrisonShipyardFrame = \
                 mission, bfa, covenant, shipyard; \
             local calls = {}; local original = HideUIPanel; \
             HideUIPanel = function(frame) calls[#calls + 1] = frame end; \
             local loaded = C_AddOns.IsAddOnLoaded('Blizzard_GarrisonUI'); \
             local callable = type(HideGarrisonMissionFrames) == 'function' \
                 and type(HideGarrisonShipyardFrame) == 'function'; \
             if not callable then HideUIPanel = original; return false, false, loaded, false, false, false end; \
             HideGarrisonMissionFrames(); HideGarrisonShipyardFrame(); HideUIPanel = original; \
             return callable, loaded, #calls == 4, \
                 calls[1] == mission and calls[2] == bfa and calls[3] == covenant, \
                 calls[4] == shipyard, true",
        )
        .expect("selected Garrison bootstrap hide wrappers should run");
    assert_eq!(
        wrappers_targeted_frames,
        (true, true, true, true, true, true)
    );
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_mission_hover_displays_each_supplied_threat(env: &WowLuaEnv) {
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).unwrap();
    env.exec(r#"
        local t=Enum.GarrisonFollowerType.FollowerType_6_0_GarrisonFollower
        local function mission(id,name)
            return {missionID=id,name=name,followerTypeID=t,level=80,durationSeconds=3600,duration='1 hour',
                timeLeft='',xp=100,canBeCompleted=false,rewards={},inProgress=false,completed=false}
        end
        A_Admin.SetGarrisonMissions({mission(900001,'Supply Run'),mission(900002,'Harbor Patrol')})
        for _, row in ipairs({{900001,'Supply Run',134400,11,'11',true},{900002,'Harbor Patrol',136243,12,'',false}}) do
            A_Admin.SetGarrisonMissionThreats(row[1],string.format([[
                {"enemies":[{"mechanics":[{"mechanicTypeID":%d,"icon":%d,"name":"Threat","factor":1,
                "description":"Supplied threat"}]}],"bonusMechanicIds":[%s]}]],row[4],row[3],row[5]))
        end
        ShowGarrisonMissionFrameForFollowerType(t)
        for _, row in ipairs({{900001,'Supply Run',134400,true},{900002,'Harbor Patrol',136243,false}}) do
            local f=EnumerateFrames()
            while f and not (f:IsVisible() and f.info and f.info.missionID==row[1] and f:GetScript('OnEnter')) do f=EnumerateFrames(f) end
            assert(f,'mission row missing')
            A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f)
            local threat=GarrisonMissionListTooltipThreatsFrame.Threats[1]
            assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText()==row[2], 'mission tooltip identity')
            assert(threat:IsVisible() and threat.Icon:GetTextureFileID()==row[3], 'wrong threat icon')
            assert(threat.Check:IsShown()==row[4], 'wrong counter check')
            GameTooltip:Hide()
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_monument_panel_previews_saves_and_reverts_supplied_trophies(env: &WowLuaEnv) {
    load_garrison_dependencies_after_fork(env);
    load_addon(&env.loader_env(), &garrison_ui_toc()).unwrap();
    for (base, first, second, extra) in [(700, "First", "Second", false), (900, "Third", "Fourth", true)] {
        supply_monument(env, base, first, second, extra);
        env.fire_event("GARRISON_MONUMENT_SHOW_UI").unwrap();
        env.exec(&format!("assert(GarrisonMonumentFrame:IsShown()); assert(GarrisonMonumentFrame.Text:GetText() == '{first}')")).unwrap();
        env.exec("GarrisonMonuntmentFrame_UpdateSelectedTrophyID(1)").unwrap();
        env.exec(&format!("assert(GarrisonMonumentFrame.Text:GetText() == '{second}'); assert(not GarrisonMonumentFrame.Body.Lock:IsShown())")).unwrap();
        assert_eq!(env.state().borrow().monument.preview_id, Some(base+2));
        env.exec("GarrisonMonuntmentFrame_SaveSelection()").unwrap();
        assert_eq!(env.state().borrow().monument.saved_id, Some(base+2));
        env.exec("GarrisonMonuntmentFrame_UpdateSelectedTrophyID(1); assert(GarrisonMonumentFrame.Body.Lock:IsShown())").unwrap();
        assert_eq!(env.state().borrow().monument.preview_id, Some(base+3));
        env.exec("GarrisonMonuntmentFrame_SaveSelection()").unwrap();
        assert_eq!(env.state().borrow().monument.preview_id, Some(base+2));
        if extra {
            env.exec("GarrisonMonuntmentFrame_UpdateSelectedTrophyID(1); assert(GarrisonMonumentFrame.Text:GetText() == 'Extra')").unwrap();
        }
        env.exec("GarrisonMonuntmentFrame_UpdateSelectedTrophyID(1); assert(not GarrisonMonumentFrame.Body.Lock:IsShown())").unwrap();
        assert_eq!(env.state().borrow().monument.preview_id, Some(0));
        env.exec("GarrisonMonuntmentFrame_UpdateSelectedTrophyID(-1)").unwrap();
        assert_eq!(env.state().borrow().monument.preview_id, Some(base + if extra {4} else {3}));
    }
}
}

#[cfg(feature = "client-retail")]
fn supply_monument(env: &WowLuaEnv, base: u32, first: &str, second: &str, extra: bool) {
    use wow_ui_sim::c_api::c_trophy::{MATCH_CONDITION_SUCCESS, MonumentState, MonumentTrophy};
    let mut trophies: Vec<_> = [
        (base + 1, first, MATCH_CONDITION_SUCCESS),
        (base + 2, second, MATCH_CONDITION_SUCCESS),
        (base + 3, "Locked", 34),
    ]
    .into_iter()
    .map(|(id, name, lock_code)| MonumentTrophy {
        id,
        name: Some(name.to_string()),
        lock_code,
        lock_reason: 0,
    })
    .collect();
    if extra {
        trophies.push(MonumentTrophy {
            id: base + 4,
            name: Some("Extra".to_string()),
            lock_code: MATCH_CONDITION_SUCCESS,
            lock_reason: 0,
        });
    }
    env.state().borrow_mut().monument = MonumentState {
        trophies,
        saved_id: Some(base + 1),
        preview_id: Some(base + 1),
    };
}
