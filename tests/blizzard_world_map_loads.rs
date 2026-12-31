use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available")
}

fn world_map_dir() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_WorldMap")
}

fn world_map_toc() -> PathBuf {
    wow_ui_sim::loader::find_toc_file(&world_map_dir()).expect("Blizzard_WorldMap TOC resolves")
}

const REQUIRED_DEPS: &[&str] = &[
    "Blizzard_MapCanvas",
    "Blizzard_SharedMapDataProviders",
    "Blizzard_HelpPlate",
];

const MAINLINE_BODY_FILES: &[&str] = &[
    "QuestLogOwnerMixin.lua",
    "MapTexturePreloader.lua",
    "WM_WorldQuestDataProvider.xml",
    "WM_EventOverlayDataProvider.xml",
    "WM_DebugDataProvider.xml",
    "Blizzard_WorldMapTemplates.xml",
    "Blizzard_WorldMap.xml",
];

// The PTR Mainline TOC lists the family constants, templates, and overrides
// explicitly; the plunderstorm entries stay filtered out.
const PTR_MAINLINE_BODY_FILES: &[&str] = &[
    "Mainline/Blizzard_WorldMapConstants.lua",
    "QuestLogOwnerMixin.lua",
    "MapTexturePreloader.lua",
    "WM_WorldQuestDataProvider.xml",
    "WM_EventOverlayDataProvider.xml",
    "WM_DebugDataProvider.xml",
    "Mainline/Blizzard_WorldMapTemplates.xml",
    "Blizzard_WorldMapTemplates.xml",
    "Blizzard_WorldMapTemplates.lua",
    "Mainline/Blizzard_WorldMapTemplates.lua",
    "Blizzard_WorldMap.lua",
    "Blizzard_WorldMap.xml",
];

// The pinned Forever TOC resolves `[Game]` to Camelot, so the Camelot
// constants/templates/overrides replace the Mainline ones gated out there.
const FOREVER_BODY_FILES: &[&str] = &[
    "Camelot/Blizzard_WorldMapConstants.lua",
    "QuestLogOwnerMixin.lua",
    "MapTexturePreloader.lua",
    "WM_WorldQuestDataProvider.xml",
    "WM_EventOverlayDataProvider.xml",
    "WM_DebugDataProvider.xml",
    "Camelot/Blizzard_WorldMapTemplates.xml",
    "Blizzard_WorldMapTemplates.xml",
    "Blizzard_WorldMapTemplates.lua",
    "Camelot/Blizzard_WorldMapTemplates.lua",
    "Blizzard_WorldMap.lua",
    "Camelot/Blizzard_WorldMap.lua",
    "Blizzard_WorldMap.xml",
];

// The classic `_Mists.toc` maps the Cata\WorldMap pair; the Era/Anniversary
// `_Vanilla.toc` maps the Vanilla pair and keeps `LoadOnDemand: 0`.
const MISTS_BODY_FILES: &[&str] = &[
    "Wrath/QuestLogOwnerMixin.lua",
    "MapTexturePreloader.lua",
    "WM_WorldQuestDataProvider.xml",
    "WM_InvasionDataProvider.xml",
    "WM_DebugDataProvider.xml",
    "Blizzard_WorldMapTemplates.xml",
    "Cata/Blizzard_WorldMap.lua",
    "Cata/Blizzard_WorldMap.xml",
    "Blizzard_WorldMapTooltip.xml",
];

const VANILLA_BODY_FILES: &[&str] = &[
    "MapTexturePreloader.lua",
    "WM_WorldQuestDataProvider.xml",
    "WM_InvasionDataProvider.xml",
    "WM_DebugDataProvider.xml",
    "Blizzard_WorldMapTemplates.xml",
    "Vanilla/Blizzard_WorldMap.lua",
    "Blizzard_WorldMap.xml",
    "Blizzard_WorldMapTooltip.xml",
];

fn mainline_body_files() -> &'static [&'static str] {
    if toc_layout::mists() {
        MISTS_BODY_FILES
    } else if toc_layout::classic_cache() {
        VANILLA_BODY_FILES
    } else if toc_layout::forever() {
        FOREVER_BODY_FILES
    } else if toc_layout::unified_toc_tree() {
        PTR_MAINLINE_BODY_FILES
    } else {
        MAINLINE_BODY_FILES
    }
}

const PRIMARY_MIXINS: &[&str] = &[
    "WorldMapMixin",
    "WorldMapTutorialMixin",
    "QuestLogOwnerMixin",
    "WorldMap_WorldQuestDataProviderMixin",
    "WorldMap_WorldQuestPinMixin",
    "WorldMap_EventOverlayDataProviderMixin",
    "WorldMap_EventOverlayPinMixin",
];

const GM_CLIENT_GATED_MIXINS: &[&str] = &[
    "WorldMap_DebugDataProviderMixin",
    "WorldMap_DebugObjectPinMixin",
    "WorldMap_DebugPortLocPinMixin",
];

const TEMPLATE_MIXINS: &[&str] = &[
    "WorldMapFloorNavigationFrameMixin",
    "WorldMapTrackingOptionsFilterCounterMixin",
    "WorldMapTrackingOptionsButtonMixin",
    "WorldMapTrackingPinButtonMixin",
    "WorldMapNavBarMixin",
    "WorldMapNavBarButtonMixin",
    "WorldMapSidePanelToggleMixin",
    "WorldMapZoneTimerMixin",
    "WorldMapThreatFrameMixin",
    "WorldMapThreatEyeMixin",
];

const VIRTUAL_TEMPLATES: &[&str] = &[
    "WorldMapFrameTemplate",
    "WorldMap_WorldQuestPinTemplate",
    "WorldMapInvasionOverlayPinTemplate",
    "WorldMapThreatOverlayPinTemplate",
    "WorldMap_DebugObjectPinTemplate",
    "WorldMap_DebugPortLocPinTemplate",
    "WorldMapFloorNavigationFrameTemplate",
    "WorldMapTrackingOptionsButtonTemplate",
    "WorldMapTrackingPinButtonTemplate",
    "WorldMapNavBarTemplate",
    "WorldMapSidePanelToggleTemplate",
    "WorldMapZoneTimerTemplate",
    "WorldMapThreatFrameTemplate",
];

fn load_full_game_ui() -> WowLuaEnv {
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

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

// Literal cached inputs absent from Wrath manifest1-382/cache; behavior cases stay enabled.
post_wrath_ui_fixture! {
#[test]
fn find_toc_file_resolves_mainline_variant() {
    let resolved = find_toc_file(&world_map_dir()).expect("Blizzard_WorldMap TOC should resolve");
    assert_eq!(
        resolved.file_name().and_then(|name| name.to_str()),
        Some(toc_layout::expected_toc_name("Blizzard_WorldMap").as_str()),
        "find_toc_file resolves the active profile's WorldMap TOC: Retail ships `_Mainline.toc`, \
         Mists `_Mists.toc` and Era/Anniversary `_Vanilla.toc`"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_declares_three_required_deps_via_singular_directive() {
    let toc = TocFile::from_file(&world_map_toc()).expect("Blizzard_WorldMap TOC should parse");

    let deps: Vec<String> = toc.dependencies().to_vec();
    let expected_deps: Vec<String> = if toc_layout::classic_cache() {
        vec![
            "Blizzard_MapCanvas".to_string(),
            "Blizzard_SharedMapDataProviders".to_string(),
        ]
    } else {
        REQUIRED_DEPS.iter().map(|s| s.to_string()).collect()
    };
    assert_eq!(
        deps,
        expected_deps,
        "Blizzard_WorldMap declares `## RequiredDep: Blizzard_MapCanvas, Blizzard_SharedMapDataProviders, \
         Blizzard_HelpPlate` (singular `RequiredDep` with a comma-list of 3 deps). FIRST campaign \
         addon analyzed exercising the multi-dep singular RequiredDep variant — toc.rs:210-217 \
         resolves comma-split values from any of `RequiredDep` / `Dependencies` / `RequiredDeps` \
         keys through the same accessor, so this 3-dep list collapses to the standard \
         dependencies() vector"
    );

    assert_eq!(toc.is_load_on_demand(), false);
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    assert!(toc.optional_deps().is_empty());
    assert!(toc.saved_variables().is_empty());
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_omits_allow_load_directives() {
    let toc = TocFile::from_file(&world_map_toc()).expect("Blizzard_WorldMap TOC should parse");

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "Without `## AllowLoad`, allows_screen falls through to the default Game-only branch"
    );
    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        assert!(
            !toc.allows_screen(screen),
            "Without `## AllowLoad`, allows_screen rejects glue screen {screen:?}"
        );
    }

    assert!(
        !toc.is_game_type_restricted(),
        "the active profile's WorldMap TOC admits its own game type, so is_game_type_restricted \
         returns false"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_body_excludes_plunderstorm_files_on_mainline_build() {
    let toc = TocFile::from_file(&world_map_toc()).expect("Blizzard_WorldMap TOC should parse");

    let body_files: Vec<String> = toc
        .files
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();

    assert_eq!(
        body_files,
        mainline_body_files()
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        "TOC body must collapse to the Mainline entries on a mainline build — the 2 lines tagged \
         `[AllowLoadGameType plunderstorm]` (WoWLabs/WM_WoWLabsAreaDataProvider.lua + .xml) are \
         dropped at push_file_entry's is_allowed_game_type guard since plunderstorm is not in \
         {{mainline, standard}}. FIRST campaign addon analyzed exercising the per-file \
         game-type gate (distinct from Blizzard_WorldLootObjectList's TOP-LEVEL \
         `## AllowLoadGameType: plunderstorm`, which restricts the entire addon)"
    );

    let excluded: &[&str] = if toc_layout::classic_cache() {
        &[]
    } else {
        &[
            "WoWLabs/WM_WoWLabsAreaDataProvider.lua",
            "WoWLabs/WM_WoWLabsAreaDataProvider.xml",
            "WoWLabs\\WM_WoWLabsAreaDataProvider.lua",
            "WoWLabs\\WM_WoWLabsAreaDataProvider.xml",
        ]
    };
    for excluded_file in excluded {
        assert!(
            !body_files.iter().any(|f| f == excluded_file),
            "TOC body must NOT include `{excluded_file}` on a mainline build"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn toc_raw_bytes_pin_directives_and_per_file_gates() {
    let raw = std::fs::read_to_string(world_map_toc()).expect("Blizzard_WorldMap TOC should read");

    let required: &[&str] = if toc_layout::classic_cache() {
        &[
            "## Title: Blizzard World Map UI",
            "## Author: Blizzard Entertainment",
            "## RequiredDep: Blizzard_MapCanvas, Blizzard_SharedMapDataProviders",
            "## AllowLoad: game",
        ]
    } else {
        &[
            "## Title: Blizzard_WorldMap",
            "## Author: Blizzard Entertainment",
            "## RequiredDep: Blizzard_MapCanvas, Blizzard_SharedMapDataProviders, Blizzard_HelpPlate",
        ]
    };
    for directive in required {
        assert!(
            raw.contains(directive),
            "TOC must contain directive line `{directive}`"
        );
    }

    if toc_layout::classic_cache() {
        assert!(raw.contains("## AllowLoadGameType:"));
        return;
    }
    assert!(
        raw.contains("WoWLabs/WM_WoWLabsAreaDataProvider.lua [AllowLoadGameType plunderstorm]"),
        "TOC raw bytes must pin the per-file `[AllowLoadGameType plunderstorm]` annotation on \
         the WoWLabs lua file at line 10 — push_file_entry strips this annotation before \
         pushing to the files vec, so the parsed body won't show it; the raw assertion preserves \
         evidence that the inline gate exists"
    );
    assert!(
        raw.contains("WoWLabs/WM_WoWLabsAreaDataProvider.xml [AllowLoadGameType plunderstorm]"),
        "TOC raw bytes must pin the per-file gate on the matching WoWLabs xml at line 11"
    );

    for absent_directive in [
        "## Version:",
        "## Notes:",
        "## DefaultState:",
        "## Dependencies:",
        "## RequiredDeps:",
        "## OptionalDeps:",
        "## SavedVariables:",
        "## LoadOnDemand:",
        "## LoadFirst:",
        "## AllowLoad:",
        "## AllowLoadGameType:",
    ] {
        assert!(
            !raw.contains(absent_directive),
            "TOC must NOT contain `{absent_directive}` — Blizzard_WorldMap declares only \
             Title + Author + RequiredDep at the top level"
        );
    }
}
}

#[test]
fn dep_directories_exist_on_disk() {
    if cfg!(feature = "client-wrath") {
        let toc = crate::common::native_framexml_toc();
        for file in ["UIPanelTemplates.xml", "WorldMapFrame.xml"] {
            assert!(
                toc.files
                    .iter()
                    .any(|path| path == std::path::Path::new(file)),
                "native dependency absent from committed FrameXML order: {file}"
            );
            assert!(
                toc.addon_dir.join(file).is_file(),
                "native dependency missing on disk: {file}"
            );
        }
        return;
    }
    for dep in REQUIRED_DEPS {
        let dir = blizzard_ui_dir().join(dep);
        assert!(
            dir.is_dir(),
            "Required dep directory `{dep}` must exist on disk at `{}`",
            dir.display()
        );
        let toc = find_toc_file(&dir);
        assert!(
            toc.is_some(),
            "Required dep `{dep}` must have a discoverable TOC"
        );
    }
}

post_wrath_ui_fixture! {
#[test]
fn appears_in_game_eager_discovery() {
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let found = addons.iter().any(|(name, _)| name == "Blizzard_WorldMap");
    assert!(
        found,
        "Blizzard_WorldMap must appear in Game eager discovery — eager (no LoadOnDemand), \
         not game-type-restricted at the top level, AllowLoad defaults to Game"
    );
}
}

#[test]
fn absent_from_glue_screen_auto_discovery() {
    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen);
        let found = addons.iter().any(|(name, _)| name == "Blizzard_WorldMap");
        assert!(
            !found,
            "Blizzard_WorldMap must NOT appear in {screen:?} auto-discovery (default Game-only)"
        );
    }
}

prefork_full_ui_case! {
fn loads_without_addon_specific_lua_errors(env: &WowLuaEnv) {

    let load_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| {
            message.contains("Blizzard_WorldMap")
                || message.contains("WorldMapFrame")
                || message.contains("WorldMapMixin")
                || message.contains("QuestLogOwnerMixin")
        })
        .cloned()
        .collect();
    assert!(
        load_errors.is_empty(),
        "Blizzard_WorldMap emitted addon-specific Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn is_addon_loaded_after_eager_pass(env: &WowLuaEnv) {

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_WorldMap')")
        .expect("IsAddOnLoaded probe should succeed");
    assert!(
        loaded,
        "C_AddOns.IsAddOnLoaded('Blizzard_WorldMap') must return true after the eager Game pass"
    );

    for dep in REQUIRED_DEPS {
        let dep_loaded: bool = env
            .eval(&format!("return C_AddOns.IsAddOnLoaded('{dep}')"))
            .unwrap_or_else(|err| panic!("dep {dep} probe failed: {err}"));
        assert!(
            dep_loaded,
            "Required dep `{dep}` must also be loaded — eager discovery resolves the dep chain"
        );
    }
}
}

prefork_full_ui_case! {
fn primary_mixins_publish_at_globals(env: &WowLuaEnv) {

    for mixin_name in PRIMARY_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin_name})"))
            .unwrap_or_else(|err| panic!("{mixin_name} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin_name} must publish at `_G` as a table — file-scope mixin declaration in the \
             corresponding lua file (Blizzard_WorldMap.lua / QuestLogOwnerMixin.lua / \
             WM_WorldQuestDataProvider.lua / WM_EventOverlayDataProvider.lua)"
        );
    }
}
}

prefork_full_ui_case! {
fn debug_data_provider_mixins_remain_gated_off_for_non_gm_clients(env: &WowLuaEnv) {

    for mixin_name in GM_CLIENT_GATED_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin_name})"))
            .unwrap_or_else(|err| panic!("{mixin_name} probe failed: {err}"));
        assert_eq!(
            kind, "nil",
            "{mixin_name} must remain unpublished — WM_DebugDataProvider.lua early-returns when \
             `IsGMClient()` is false (line 1-3), so the file-scope mixin assignments at lines 5, \
             131, and 154 are skipped. The simulator's `IsGMClient` always returns false."
        );
    }
}
}

prefork_full_ui_case! {
fn template_mixins_publish_from_world_map_templates_lua(env: &WowLuaEnv) {

    for mixin_name in TEMPLATE_MIXINS {
        let kind: String = env
            .eval(&format!("return type({mixin_name})"))
            .unwrap_or_else(|err| panic!("{mixin_name} probe failed: {err}"));
        assert_eq!(
            kind, "table",
            "{mixin_name} must publish at `_G` as a table — declared in \
             Blizzard_WorldMapTemplates.lua and consumed by the corresponding XML \
             `mixin=\"{mixin_name}\"` attribute. The lua is loaded via \
             `<Script file=\"Blizzard_WorldMapTemplates.lua\"/>` at line 3 of \
             Blizzard_WorldMapTemplates.xml — the lua is NOT in the TOC body itself"
        );
    }
}
}

prefork_full_ui_case! {
fn xml_templates_register_in_template_registry(env: &WowLuaEnv) {
    let _ = env;

    for template_name in VIRTUAL_TEMPLATES {
        assert!(
            wow_ui_sim::xml::get_template(template_name).is_some(),
            "{template_name} (`<Frame virtual=\"true\">` from one of the WorldMap XMLs) must be \
             registered in the template registry after the addon loads"
        );
    }
}
}

prefork_full_ui_case! {
fn world_map_frame_publishes_with_dual_mixin_and_parent_uiparent(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(WorldMapFrame)")
        .expect("WorldMapFrame probe should succeed");
    assert_eq!(
        kind, "table",
        "WorldMapFrame must publish at `_G` as a table — declared at \
         Blizzard_WorldMap.xml:28 with `parent=\"UIParent\"` `inherits=\"WorldMapFrameTemplate\"` \
         and `frameBuffer=\"true\"`. The template at xml:5 carries `mixin=\"QuestLogOwnerMixin, \
         WorldMapMixin\"` (comma-list of TWO mixins — both copy onto the frame). \
         frameBuffer=\"true\" puts the frame on its own render target so the map's heavy \
         per-frame redraw doesn't dirty the rest of the UI"
    );

    let name: String = env
        .eval("return WorldMapFrame:GetName()")
        .expect("WorldMapFrame:GetName() probe should succeed");
    assert_eq!(name, "WorldMapFrame");
}
}

prefork_full_ui_case! {
fn world_map_frame_carries_blackout_and_border_children(env: &WowLuaEnv) {

    let blackout_kind: String = env
        .eval("return type(WorldMapFrame.BlackoutFrame)")
        .expect("WorldMapFrame.BlackoutFrame probe should succeed");
    assert_eq!(
        blackout_kind, "table",
        "WorldMapFrame.BlackoutFrame parentKey child must publish — declared at \
         Blizzard_WorldMap.xml:30 with frameStrata=\"LOW\" and a BACKGROUND-layer Blackout \
         texture (rgba=0,0,0,1) anchored to UIParent. This is the fullscreen black overlay \
         shown when the world map is maximized"
    );

    let border_kind: String = env
        .eval("return type(WorldMapFrame.BorderFrame)")
        .expect("WorldMapFrame.BorderFrame probe should succeed");
    assert_eq!(
        border_kind, "table",
        "WorldMapFrame.BorderFrame parentKey child must publish — declared at xml:43 inheriting \
         `PortraitFrameTemplateMinimizable` with `frameStrata=\"HIGH\"` and `setAllPoints=\"true\"`. \
         Owns the Tutorial button (MainHelpPlateButton mixin chain), the MaximizeMinimizeFrame \
         (anchored RIGHT to its CloseButton's LEFT), and the InsetBorderTop texture inheriting \
         `_UI-Frame-InnerTopTile`"
    );
}
}

prefork_full_ui_case! {
fn world_map_frame_template_carries_scroll_container(env: &WowLuaEnv) {

    let scroll_kind: String = env
        .eval("return type(WorldMapFrame.ScrollContainer)")
        .expect("WorldMapFrame.ScrollContainer probe should succeed");
    assert_eq!(
        scroll_kind, "table",
        "WorldMapFrame.ScrollContainer parentKey child must publish — declared on the template \
         at xml:12 inheriting `MapCanvasFrameScrollContainerTemplate` (provided by the \
         Blizzard_MapCanvas dep at the top of the dep chain). This is the frame that hosts the \
         actual map canvas: pan/zoom/pin-rendering all happen inside the ScrollContainer's \
         content frame"
    );
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn world_map_hide_closes_only_the_map_interaction() {
    let env = load_full_game_ui();
    env.exec(r#"
        mapHideEvents = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('PLAYER_INTERACTION_MANAGER_FRAME_HIDE')
        listener:SetScript('OnEvent', function(_, _, interaction) table.insert(mapHideEvents, interaction) end)
        WorldMapFrame:Show()
    "#).unwrap();
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(29);
    env.exec("WorldMapFrame:Hide()").unwrap();
    assert!(
        !env.state()
            .borrow()
            .active_player_interactions
            .contains(&29)
    );
    env.exec(
        r#"
        assert(#mapHideEvents == 1 and mapHideEvents[1] == 29)
        assert(select('#', C_Map.CloseWorldMapInteraction()) == 0)
        assert(#mapHideEvents == 1)
    "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(17);
    env.exec("C_Map.CloseWorldMapInteraction(); assert(#mapHideEvents == 1)")
        .unwrap();
    assert!(
        env.state()
            .borrow()
            .active_player_interactions
            .contains(&17)
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn world_map_zone_timer_consumes_supplied_pvp_world_states() {
    let env = load_full_game_ui();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    {
        let mut state = env.state().borrow_mut();
        state.outdoor_pvp_world_state.values.extend([
            (3801, 1),
            (4354, now + 3600),
            (5387, 1),
            (5332, now + 1800),
        ]);
    }
    env.exec(
        r#"
        WorldMapFrame:SetMapID(123)
        TestOutdoorTimer = CreateFrame('Frame', nil, WorldMapFrame, 'WorldMapZoneTimerTemplate')
        WorldMapZoneTimerMixin.OnUpdate(TestOutdoorTimer, 0)
        assert(TestOutdoorTimer.TimeLabel:IsShown() and #TestOutdoorTimer.TimeLabel:GetText() > 0)
        local first = C_PvP.GetOutdoorPvPWaitTime(123)
        assert(first > 3500 and first <= 3600)
        assert(C_PvP.GetOutdoorPvPWaitTime('123.9') > 3500)
        assert(not pcall(C_PvP.GetOutdoorPvPWaitTime))
        assert(not pcall(C_PvP.GetOutdoorPvPWaitTime, {}))
        WorldMapFrame:SetMapID(244)
        WorldMapZoneTimerMixin.OnUpdate(TestOutdoorTimer, 0)
        assert(TestOutdoorTimer.TimeLabel:IsShown())
        local second = C_PvP.GetOutdoorPvPWaitTime(244)
        assert(second > 1700 and second <= 1800)
        assert(C_PvP.GetOutdoorPvPWaitTime(999999) == nil)
    "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .outdoor_pvp_world_state
        .values
        .insert(5387, 0);
    env.exec(
        r#"
        WorldMapZoneTimerMixin.OnUpdate(TestOutdoorTimer, 0)
        assert(not TestOutdoorTimer.TimeLabel:IsShown())
        assert(C_PvP.GetOutdoorPvPWaitTime(244) == nil)
    "#,
    )
    .unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.outdoor_pvp_world_state.values.insert(5387, 1);
        state.outdoor_pvp_world_state.values.insert(5332, now - 1);
    }
    env.exec("assert(C_PvP.GetOutdoorPvPWaitTime(244) == nil)")
        .unwrap();
    env.state()
        .borrow_mut()
        .outdoor_pvp_world_state
        .values
        .remove(&5332);
    env.exec("assert(C_PvP.GetOutdoorPvPWaitTime(244) == nil)")
        .unwrap();
}

#[test]
#[cfg(feature = "client-retail")]
fn world_map_tracking_filters_default_to_visible() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        local button = CreateFromMixins(WorldMapTrackingOptionsButtonMixin)
        button:BuildFilterTable()
        -- Retail 70688 initialized default tracking mask 0x2f5aef.
        -- sets AccountCompletedQuests (2097152) and clears TrivialQuests (1024).
        assert(button:GetWorldMapFilter('showAccountCompletedQuests'):Get() == true)
        assert(button:GetWorldMapFilter('trivialQuests'):Get() == false)
        assert(not pcall(C_Minimap.IsFilteredOut, {}))
    "#,
    )
    .expect("WorldMapFilterMixin should read default tracking visibility");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_minimap_tracking_static_filters_use_real_mask() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        local auction = MinimapUtil.GetFilterIndexForFilterID(1)
        local flight = MinimapUtil.GetFilterIndexForFilterID(8)
        assert(auction and flight and auction < flight)
        local info = C_Minimap.GetTrackingInfo(flight)
        assert(info.texture == 136456 and info.type == 'other' and info.subType == -1)
        assert(info.spellID == nil)
        assert(C_Minimap.GetDefaultTrackingValue(8))
        assert(not C_Minimap.GetDefaultTrackingValue(1))
        C_Minimap.SetTracking(auction, true)
        C_Minimap.SetTracking(flight, false)
        assert(not C_Minimap.IsFilteredOut(1))
        assert(C_Minimap.IsFilteredOut(8))
        assert(not C_Minimap.IsFilteredOut(9))
        assert(not C_Minimap.IsFilteredOut(0))
        assert(C_Minimap.GetTrackingInfo(auction).active)
        assert(not C_Minimap.GetTrackingInfo(flight).active)
        "#,
    )
    .expect("Forever minimap filters should expose and update native tracking rows");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_tracking_rows_respect_class_and_initial_cvar() {
    for (class, mask, expected_count, poison, ammo) in [
        (1, "1", 24, false, true),
        (2, "8", 23, false, false),
        (4, "8", 25, true, true),
    ] {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        {
            let state = env.state();
            let mut state = state.borrow_mut();
            state.player.class_index = class;
            state.cvars.set_imported("minimapTrackedInfov4", mask);
        }
        let result: (i32, bool, bool, bool, bool) = env
            .eval(
                r#"
                local poison, ammo = false, false
                for i = 1, C_Minimap.GetNumTrackingTypes() do
                    local filter = C_Minimap.GetTrackingFilter(i).filterID
                    if filter == 1048576 then poison = true end
                    if filter == 16777216 then ammo = true end
                end
                return C_Minimap.GetNumTrackingTypes(), poison, ammo,
                       C_Minimap.IsFilteredOut(1), C_Minimap.IsFilteredOut(8)
                "#,
            )
            .expect("tracking rows should reflect player class and CVar");
        assert_eq!(
            result,
            (expected_count, poison, ammo, mask != "1", mask != "8")
        );
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_tracking_wm77b_default_and_mutations() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    assert_eq!(
        env.state()
            .borrow()
            .cvars
            .get_default("minimapTrackedInfov4")
            .as_deref(),
        Some("2162728")
    );
    env.state()
        .borrow()
        .cvars
        .set_imported("minimapTrackedInfov4", "8");
    env.exec(
        r#"
        local index
        for i = 1, C_Minimap.GetNumTrackingTypes() do
            if C_Minimap.GetTrackingFilter(i).filterID == 1 then index = i end
        end
        assert(index)
        C_Minimap.SetTracking(index, true)
        assert(not C_Minimap.IsFilteredOut(1) and not C_Minimap.IsFilteredOut(8))
        assert(GetCVar('minimapTrackedInfov4') == '8')
        C_Minimap.ClearAllTracking()
        assert(C_Minimap.IsFilteredOut(1) and C_Minimap.IsFilteredOut(8))
        assert(GetCVar('minimapTrackedInfov4') == '8')
    "#,
    )
    .expect("tracking changes should affect only the in-memory static mask");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_tracking_wm77b_clear_without_player_preserves_unrelated_bits() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    {
        let state = env.state();
        let mut state = state.borrow_mut();
        state.minimap_tracking_mask = Some(0x83ff_ffff);
        state.player.present = false;
        state.cvars.set_imported("minimapTrackedInfov4", "8");
    }
    env.exec("C_Minimap.ClearAllTracking(); assert(GetCVar('minimapTrackedInfov4') == '8')")
        .expect("clear should not write the CVar");
    assert_eq!(
        env.state().borrow().minimap_tracking_mask,
        Some(0x8200_0000)
    );
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_empty_talent_query_accepts_distinct_coordinates() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        assert(C_SpecializationInfo.GetTalentInfo({tier = 1, column = 1}) == nil)
        assert(C_SpecializationInfo.GetTalentInfo({tier = 2, column = 3, isInspect = true}) == nil)
        assert(not pcall(C_SpecializationInfo.GetTalentInfo, {column = 1}))
        assert(not pcall(C_SpecializationInfo.GetTalentInfo, {tier = 1}))
        "#,
    )
    .expect("Forever's unpopulated legacy grid should validate the query");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_quest_trivial_ranges_reach_original_consumers() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        assert(UnitQuestTrivialLevelRange('player') == 5)
        assert(UnitQuestTrivialLevelRangeScaling('player') == 5)
        assert(C_QuestLog.GetTrivialRange() == 5)
        assert(DifficultyUtil.GetRelativeDifficultyColor(30, 25) == QuestDifficultyColors.standard)
        assert(DifficultyUtil.GetRelativeDifficultyColor(30, 24) == QuestDifficultyColors.trivial)
        assert(NameplateLevelFrameMixin:GetDifficultyColor(-5) == EASY_DIFFICULTY_COLOR)
        assert(NameplateLevelFrameMixin:GetDifficultyColor(-6) == TRIVIAL_DIFFICULTY_COLOR)
        "#,
    )
    .expect("Forever consumers should receive the unconfigured trivial ranges");
    env.state().borrow_mut().player.present = false;
    env.exec("assert(C_QuestLog.GetTrivialRange() == 0)")
        .expect("missing player has no quest trivial range");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_world_map_trivial_quest_filter_tracks_map_settings() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        local button = CreateFromMixins(WorldMapTrackingOptionsButtonMixin)
        button:BuildFilterTable()
        local filter = button:GetWorldMapFilter('trivialQuests')
        local filterID = Enum.MinimapTrackingFilter.TrivialQuests
        assert(filter:GetDefault() == false and filter:Get() == false)
        assert(filter:IsDefault())
        assert(not pcall(C_Minimap.IsFilteredOut, {}))

        filter:Set(true)
        local index = MinimapUtil.GetFilterIndexForFilterID(filterID)
        assert(index and C_Minimap.GetTrackingInfo(index).active == true)
        assert(filter:Get() == true and not filter:IsDefault())

        filter:ResetToDefault()
        assert(C_Minimap.GetTrackingInfo(index).active == false)
        assert(filter:Get() == false and filter:IsDefault())
        "#,
    )
    .expect("the Camelot map filter should update and reset tracking through Settings");
}

prefork_full_ui_case! {
fn world_map_show_applies_supplied_rule_strata(env: &WowLuaEnv) {
    for (value, expected) in [(4, "HIGH"), (5, "DIALOG"), (10, "MEDIUM")] {
        env.exec(&format!(r#"
            A_Admin.SetGameRule('WorldMapFrameStrata', {value})
            WorldMapFrame:SetFrameStrata('MEDIUM')
            WorldMapMixin.OnShow(WorldMapFrame)
            assert(WorldMapFrame:GetFrameStrata() == '{expected}')
        "#)).unwrap();
    }
    env.exec(r#"
        local strata = {'WORLD', 'BACKGROUND', 'LOW', 'MEDIUM', 'HIGH', 'DIALOG', 'FULLSCREEN', 'FULLSCREEN_DIALOG', 'TOOLTIP', 'BLIZZARD'}
        for value = 0, 9 do
            A_Admin.SetGameRule('WorldMapFrameStrata', value)
            assert(C_GameRules.GetGameRuleAsFrameStrata(Enum.GameRule.WorldMapFrameStrata) == strata[value + 1])
        end
        assert(not pcall(C_GameRules.GetGameRuleAsFrameStrata, -12345))
        A_Admin.SetGameRule('WorldMapFrameStrata', nil)
        assert(select('#', C_GameRules.GetGameRuleAsFrameStrata(Enum.GameRule.WorldMapFrameStrata)) == 1)
        assert(C_GameRules.GetGameRuleAsFrameStrata(Enum.GameRule.WorldMapFrameStrata) == nil)
        WorldMapFrame:SetFrameStrata('MEDIUM')
        WorldMapMixin.OnShow(WorldMapFrame)
        assert(WorldMapFrame:GetFrameStrata() == 'MEDIUM')
    "#).unwrap();
}
}
