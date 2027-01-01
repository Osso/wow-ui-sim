use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{
    fire_one_on_update_tick, fire_startup_events_for_screen, process_pending_timers,
};
use wow_ui_sim::toc::TocFile;

#[path = "common/toc_layout.rs"]
mod toc_layout;

#[path = "blizzard_map_canvas_loads/support.rs"]
mod support;

use support::*;

const EXPLORED_PIN_STATE_PROOF: &str = r#"
local mapID = {map_id}
assert(WorldMapFrame:IsShown())
assert(WorldMapFrame:GetMapID() == mapID)
local modelOverlays = C_MapExplorationInfo.GetExploredMapTextures(mapID)
assert(modelOverlays and #modelOverlays > 0, "map model should supply explored overlays")
local pin = WorldMapFrame:EnumeratePinsByTemplate("MapExplorationPinTemplate")()
assert(pin, "original provider should acquire an exploration pin")
local active = 0
local visible = 0
for texture in pin.overlayTexturePool:EnumerateActive() do
    active = active + 1
    if texture:IsShown() then visible = visible + 1 end
end
assert(active > 0 and visible > 0, "original consumer should acquire visible overlays")
assert(pin.isWaitingForLoad == nil, "exploration pin should finish loading")
assert(math.abs(pin:GetAlpha() - WorldMapFrame:GetGlobalAlpha()) < 0.001, "pin alpha should refresh")
"#;

const TWO_MAP_CANVAS_PROOF_PART_1: &str = r#"
local mapID = {map_id}
local map = WorldMapFrame
map:SetMapID(mapID)
local scroll = assert(map:GetCanvasContainer())
local child = assert(map:GetCanvas())
local layer = assert(C_Map.GetMapArtLayers(mapID)[1])
local scrollWidth, scrollHeight = scroll:GetWidth(), scroll:GetHeight()
local expectedScale = math.min(scrollWidth / layer.layerWidth, scrollHeight / layer.layerHeight)
assert(map:GetMapID() == mapID)
assert(map.SetMapID == MapCanvasMixin.SetMapID)
assert(map.SetDisplayState == QuestLogOwnerMixin.SetDisplayState)
assert(map.GetCanvas == MapCanvasMixin.GetCanvas)
assert(map.GetCanvasContainer == MapCanvasMixin.GetCanvasContainer)
assert(scroll == map.ScrollContainer and child == scroll.Child)
assert(scroll.CreateZoomLevels == MapCanvasScrollControllerMixin.CreateZoomLevels)
assert(scroll.ResetZoom == MapCanvasScrollControllerMixin.ResetZoom)
assert(scroll.InstantPanAndZoom == MapCanvasScrollControllerMixin.InstantPanAndZoom)
assert(child:GetWidth() == {expected_width} and child:GetHeight() == {expected_height})
assert(scrollWidth > 0 and scrollHeight > 0)
assert(scroll.baseScale == expectedScale)
assert(scroll.baseScale > 0 and scroll.targetScale > 0 and scroll:GetCanvasScale() > 0)
local levels = assert(scroll.zoomLevels)
assert(type(levels) == "table" and #levels > 1)
local previousScale = 0
"#;

const TWO_MAP_CANVAS_PROOF_PART_2: &str = r#"for index, level in ipairs(levels) do
  assert(level.scale > previousScale, "zoom levels must increase")
  previousScale = level.scale
end
assert(scroll:GetZoomLevelIndexForScale(levels[1].scale) == 1)
assert(scroll:GetZoomLevelIndexForScale(levels[2].scale) == 2)
assert(scroll:GetZoomLevelIndexForScale(levels[#levels].scale) == #levels)
local currentIndex = scroll:GetZoomLevelIndexForScale(scroll:GetCanvasScale())
assert(scroll:GetCurrentLayerIndex() == levels[currentIndex].layerIndex)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn world_map_navbar_shows_real_zone_hierarchy() {
    let env = load_full_game_ui();
    env.exec(NAVBAR_ZONE_PROBE)
        .expect("world map breadcrumb text");
}

#[cfg(feature = "client-retail")]
const NAVBAR_ZONE_PROBE: &str = r#"
    ToggleWorldMap()
    for _, row in ipairs({{2248, 'Khaz Algar', 'Isle of Dorn', 3840, 2560}, {84, 'Eastern Kingdoms', 'Stormwind City', 1002, 668}}) do
        WorldMapFrame:SetMapID(row[1])
        local nav = WorldMapFrame.NavBar
        nav:Refresh()
        local count = #nav.navList
        assert(count >= 3, 'world map must show its continent and zone')
        assert(nav.navList[count - 1]:GetText() == row[2], 'continent breadcrumb')
        local zone = nav.navList[count]
        assert(zone:IsShown() and zone:GetText() == row[3], 'visible zone breadcrumb')
        assert(zone.MenuArrowButton:IsShown(), 'zone dropdown is visible')
        local scroll, child = WorldMapFrame:GetCanvasContainer(), WorldMapFrame:GetCanvas()
        assert(child:GetWidth() == row[4] and child:GetHeight() == row[5], 'art-sized canvas')
        local scale = scroll.baseScale / 2
        local l, r, t, b = scroll:CalculateScrollExtentsAtScale(scale)
        assert(l == .5 and r == .5 and t == .5 and b == .5, 'small-scale extents center')
        scale = scroll.baseScale * 2
        l, r, t, b = scroll:CalculateScrollExtentsAtScale(scale)
        assert(math.abs(l - scroll:GetWidth() / (2 * scale * row[4])) < .001 and r == 1 - l)
        assert(math.abs(t - scroll:GetHeight() / (2 * scale * row[5])) < .001 and b == 1 - t)
    end
"#;

fn two_map_canvas_proof() -> String {
    [TWO_MAP_CANVAS_PROOF_PART_1, TWO_MAP_CANVAS_PROOF_PART_2].concat()
}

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
        wow_ui_sim::loader::load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);

    env
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_world_map_show_and_sustained_updates_are_error_free() {
    let env = load_full_game_ui();
    env.state().borrow_mut().lua_errors.clear();

    env.send_key_press("M", None)
        .expect("the Forever world-map binding should dispatch its handlers");
    for _ in 0..60 {
        env.state().borrow_mut().ensure_layout_rects();
        fire_one_on_update_tick(&env);
        process_pending_timers(&env);
    }

    let (shown, map_id, target_scale, quest_limit): (bool, i64, f64, i64) = env
        .eval(
            "return WorldMapFrame:IsShown(), WorldMapFrame:GetMapID(), \
             WorldMapFrame.ScrollContainer.targetScale, \
             Constants.QuestLogConsts.MAXIMUM_NUM_QUESTS_LOG_CAN_ACCEPT",
        )
        .expect("Forever world-map runtime state should be initialized");
    assert!(shown, "M should open the Forever world map");
    assert!(map_id > 0, "the Forever world map should select a map");
    assert!(target_scale > 0.0);
    assert_eq!(quest_limit, 40);

    assert_forever_map_errors_are_empty(&env);
    assert_party_quest_count_tracks_supplied_members(&env);
}

fn assert_forever_map_errors_are_empty(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "showing and ticking the Forever world map emitted Lua errors:\n{}",
        errors.join("\n")
    );
}

fn assert_party_quest_count_tracks_supplied_members(env: &WowLuaEnv) {
    let quest_id = {
        let mut state = env.state().borrow_mut();
        state.party_group_active = true;
        state.quest_log_entries.entries[0].quest_id
    };
    let party_guid: String = env.eval("return UnitGUID('party1')").unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .party_quest_ids
        .insert(party_guid.clone(), [quest_id].into_iter().collect());
    let count_script = format!("return QuestUtils_GetNumPartyMembersOnQuest({quest_id})");
    assert_eq!(env.eval::<i32>(&count_script).unwrap(), 1);
    env.state()
        .borrow_mut()
        .quest_log_entries
        .party_quest_ids
        .remove(&party_guid);
    assert_eq!(env.eval::<i32>(&count_script).unwrap(), 0);
}

fn settle_world_map(env: &WowLuaEnv) {
    for _ in 0..10 {
        fire_one_on_update_tick(env);
        process_pending_timers(env);
    }
}

fn assert_map_canvas_state(env: &WowLuaEnv, map_id: u32) {
    let (width, height) = if cfg!(feature = "client-wowforever") {
        (1002, 668)
    } else {
        (3840, 2560)
    };
    let script = two_map_canvas_proof()
        .replace("{map_id}", &map_id.to_string())
        .replace("{expected_width}", &width.to_string())
        .replace("{expected_height}", &height.to_string());
    env.exec(&script)
        .expect("original WorldMap SetMapID should build canvas state");
}

fn assert_exploration_pin_state(env: &WowLuaEnv, map_id: u32) {
    let script = EXPLORED_PIN_STATE_PROOF.replace("{map_id}", &map_id.to_string());
    env.exec(&script)
        .expect("original exploration consumer should render model data");
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_world_map_vignette_provider_uses_supplied_records() {
    let env = load_full_game_ui();
    env.eval::<()>("ToggleWorldMap()").expect("open WorldMap");
    settle_world_map(&env);
    env.exec(VIGNETTE_PROVIDER_PROOF)
        .expect("vignette consumer proof");
}

const VIGNETTE_PROVIDER_PROOF: &str = r#"
local function row(guid, mapPin, x, y, atlas)
  return { vignetteGUID=guid, uiMapID=WorldMapFrame:GetMapID(), x=x, y=y, name=guid,
    objectGUID=guid, isDead=false, onWorldMap=true, zoneInfiniteAOI=false,
    onMinimap=false, isUnique=false, inFogOfWar=false, atlasName=atlas,
    hasTooltip=false, vignetteID=1, type=Enum.VignetteType.Normal,
    rewardQuestID=0, mapPin=mapPin }
end
A_Admin.SetVignettes({row("V1", nil, 0.2, 0.3, "TaxiNode"),
  row("V2", {button={}, buttonSelected={}, underlay="", outerGlow=""}, 0.7, 0.8, "QuestNormal")})
local a = WorldMapFrame:EnumeratePinsByTemplate("VignettePinTemplate")()
local b = WorldMapFrame:EnumeratePinsByTemplate("VignettePinPOIButtonTemplate")()
assert(a and b and a.vignetteGUID == "V1" and b.vignetteGUID == "V2")
assert(a.vignetteInfo.atlasName == "TaxiNode" and b.vignetteInfo.atlasName == "QuestNormal")
local ax, ay = a:GetPosition(); local bx, by = b:GetPosition()
assert(math.abs(ax - 0.2) < 0.001 and math.abs(ay - 0.3) < 0.001 and math.abs(bx - 0.7) < 0.001 and math.abs(by - 0.8) < 0.001)
A_Admin.SetVignettes({row("V2", {button={}, buttonSelected={}, underlay="", outerGlow=""}, 0.7, 0.8, "QuestNormal")})
assert(WorldMapFrame:GetNumActivePinsByTemplate("VignettePinTemplate") == 0)
assert(WorldMapFrame:GetNumActivePinsByTemplate("VignettePinPOIButtonTemplate") == 1)
"#;

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn world_map_canvas_uses_model_for_two_maps() {
    let env = load_full_game_ui();
    let errors_before = env.state().borrow().lua_errors.clone();
    env.eval::<()>("ToggleWorldMap()")
        .expect("ToggleWorldMap should open the WorldMap");
    settle_world_map(&env);
    let maps = if cfg!(feature = "client-wowforever") {
        [1436, 1429]
    } else {
        [947, 2248]
    };
    for map_id in maps {
        assert_map_canvas_state(&env, map_id);
        settle_world_map(&env);
        assert_exploration_pin_state(&env, map_id);
    }
    let errors_after = env.state().borrow().lua_errors.clone();
    assert_eq!(errors_after, errors_before, "MapCanvas added Lua errors");
}

post_wrath_ui_fixture! {
#[test]
fn blizzard_map_canvas_find_toc_resolves_bare_variant() {
    let resolved = find_toc_file(&map_canvas_dir()).expect("Blizzard_MapCanvas TOC should resolve");
    assert_eq!(
        resolved,
        map_canvas_toc(),
        "Blizzard_MapCanvas ships exactly one bare TOC. Map canvas is the cross-flavor pan / \
         zoom / pin / data-provider scaffolding consumed by every map UI in the game \
         (WorldMap, FlightMap, BattlefieldMap, AdventureMap, HybridMinimap, HousingHouseFinder), \
         so the retail tree carries one Blizzard_MapCanvas.toc with no flavor-suffixed \
         variants — `find_toc_file` resolves to the bare file after the `_Mainline.toc` \
         lookup misses"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn blizzard_map_canvas_toc_declares_load_on_demand_with_required_deps() {
    let toc = TocFile::from_file(&map_canvas_toc()).expect("Blizzard_MapCanvas TOC parses");
    assert!(
        toc.is_load_on_demand(),
        "Blizzard_MapCanvas declares `## LoadOnDemand: 1` — deferred-load only. The map \
         canvas scaffolding has no in-world side effects of its own (no events to register, \
         no concrete frames to spawn); it only matters when one of its consumers (WorldMap, \
         FlightMap, etc) gets pulled in. The eager-load slot is therefore wasted, so the \
         addon stays in the lod_pool until a `## RequiredDep:` chain pulls it forward via \
         pull_required_lod_addons (src/loader/mod.rs:553)"
    );
    assert!(!toc.is_load_first());
    assert!(!toc.is_secure_env());
    let expected_deps: Vec<String> = if toc_layout::classic_cache() {
        Vec::new()
    } else {
        MAP_CANVAS_DEPENDENCIES.iter().map(|s| s.to_string()).collect()
    };
    assert_eq!(
        toc.dependencies(),
        expected_deps,
        "TOC declares `## RequiredDep: Blizzard_SharedXMLBase, Blizzard_MapCanvasSecureUtil` \
         — `dependencies()` reads from RequiredDep at src/toc.rs:212 (one of the three \
         aliased keys: RequiredDep / Dependencies / RequiredDeps). Blizzard_SharedXMLBase \
         supplies the CallbackRegistryMixin / TextureLoadingGroupMixin / TaggableObjectMixin \
         / CreateTexturePool / Clamp helpers, Blizzard_MapCanvasSecureUtil supplies the \
         protected pin-attribute / area-trigger contracts that bridge insecure addons into \
         the secure-only map state without taint-leaking"
    );
    assert!(toc.optional_deps().is_empty());
    assert!(
        toc.saved_variables().is_empty(),
        "Zero saved variables — map canvas is pure runtime scaffolding (mixin tables + \
         virtual templates). Persistent map-related state lives in the consumer addons \
         (WorldMap saves last-shown mapID, FlightMap saves last-known flight node) or in \
         CVars (mapAnimDuration, etc), never in this addon"
    );
    assert!(
        !toc.is_game_type_restricted(),
        "TOC omits `## AllowLoadGameType:` — `is_game_type_restricted` returns false. The \
         scaffolding is a universal contract that every shipping flavor (Mainline, Classic \
         Era, Cataclysm, MoP Classic, etc) consumes via WorldMap / FlightMap / BattlefieldMap"
    );

    assert!(
        toc.allows_screen(ScreenKind::Game),
        "Blizzard_MapCanvas omits `## AllowLoad:` — the default branch at src/toc.rs:311 \
         routes to Game-screen-only. Maps only render in-world; the glue screens \
         (login / character-select) have no map UI"
    );
    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        assert!(
            !toc.allows_screen(screen),
            "Blizzard_MapCanvas must NOT auto-discover on glue screen {screen:?} — missing \
             `## AllowLoad:` falls through to the default-Game branch at src/toc.rs:311. \
             Glue screens have no consumer addon (Blizzard_WorldMap is itself Game-only) \
             that could pull MapCanvas via dep edge"
        );
    }
}
}

post_wrath_ui_fixture! {
#[test]
fn blizzard_map_canvas_toc_lists_three_files_excluding_cross_xml_lua() {
    let toc = TocFile::from_file(&map_canvas_toc()).expect("Blizzard_MapCanvas TOC parses");
    assert_eq!(
        toc.files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>(),
        MAP_CANVAS_TOC_FILES,
        "TOC body lists exactly 3 files in load order — MapCanvas_DataProviderBase.lua \
         publishes the data-provider base + CVarDataProvider + Pin mixin, \
         MapCanvas_PinFrameLevelsManager.lua publishes the pin frame-level allocator, \
         Blizzard_MapCanvas.xml declares the 5 virtual templates and uses \
         `<Script file=\"...\"/>` to cross-load 3 additional .lua files \
         (Blizzard_MapCanvasDetailLayer.lua, MapCanvas_ScrollContainerMixin.lua, \
         Blizzard_MapCanvas.lua) NOT listed in the TOC body"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn blizzard_map_canvas_directory_holds_seven_entries() {
    let entries = std::fs::read_dir(map_canvas_dir())
        .expect("Blizzard_MapCanvas directory reads")
        .count();
    assert_eq!(
        entries, 7,
        "Directory holds exactly 7 entries — Blizzard_MapCanvas.toc + 6 source files \
         (3 TOC-listed + 3 cross-XML-loaded via `<Script file=\"...\"/>` at the top of \
         Blizzard_MapCanvas.xml: Blizzard_MapCanvasDetailLayer.lua / \
         MapCanvas_ScrollContainerMixin.lua / Blizzard_MapCanvas.lua)"
    );
}
}

post_wrath_ui_fixture! {
#[test]
fn blizzard_map_canvas_pulled_into_game_screen_via_world_map_dep_edge() {
    let game_addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    let game_found = game_addons
        .iter()
        .any(|(name, _)| name == "Blizzard_MapCanvas");
    assert!(
        game_found,
        "Blizzard_MapCanvas must surface on the Game screen even though it declares \
         `## LoadOnDemand: 1` — `pull_required_lod_addons` (src/loader/mod.rs:553) walks \
         the eager addons' RequiredDep lists and pulls each named LOD addon into the loaded \
         set. Blizzard_WorldMap (eager-loaded on Game) declares \
         `## RequiredDep: Blizzard_MapCanvas, ...` so MapCanvas gets promoted out of the \
         lod_pool into the loaded `addons` HashMap during the closure walk"
    );

    for screen in [
        ScreenKind::Login,
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
    ] {
        let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen);
        let found = addons.iter().any(|(name, _)| name == "Blizzard_MapCanvas");
        assert!(
            !found,
            "Blizzard_MapCanvas must NOT surface on glue screen {screen:?} — the \
             allows_screen filter at src/loader/mod.rs:527 strips it from BOTH addons + \
             lod_pool BEFORE pull_required_lod_addons runs (the missing `## AllowLoad:` \
             routes to Game-only at src/toc.rs:311). No glue-screen eager addon RequiredDeps \
             MapCanvas, so even ignoring the allows_screen filter, the closure walk would \
             find no entry-point"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_loads_without_addon_specific_lua_errors(env: &WowLuaEnv) {

    let load_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| {
            message.contains("Blizzard_MapCanvas")
                || message.contains("MapCanvas_DataProviderBase")
                || message.contains("MapCanvas_PinFrameLevelsManager")
                || message.contains("MapCanvas_ScrollContainerMixin")
                || message.contains("Blizzard_MapCanvasDetailLayer")
                || message.contains("MapCanvasMixin")
                || message.contains("MapCanvasScrollControllerMixin")
                || message.contains("MapCanvasDataProviderMixin")
                || message.contains("MapCanvasPinMixin")
                || message.contains("MapCanvasDetailLayerMixin")
                || message.contains("MapCanvasPinFrameLevelsManagerMixin")
        })
        .cloned()
        .collect();
    assert!(
        load_errors.is_empty(),
        "Blizzard_MapCanvas emitted addon-specific Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_is_addon_loaded_after_dep_edge_pull(env: &WowLuaEnv) {

    let loaded: bool = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_MapCanvas')")
        .expect("IsAddOnLoaded probe succeeds");
    assert!(
        loaded,
        "C_AddOns.IsAddOnLoaded('Blizzard_MapCanvas') must return true after the eager \
         Game-screen boot pipeline — proves the pull_required_lod_addons walk promoted the \
         LOD addon from the lod_pool to the loaded set via the Blizzard_WorldMap \
         RequiredDep edge, AND that the standard load_addon path then ran its source files \
         + registered the addon name in the loaded-set"
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_canvas_mixin_with_callback_registry_inheritance(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasMixin)")
        .expect("MapCanvasMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasMixin must publish at `_G` as a table — declared at \
         Blizzard_MapCanvas.lua:1 as `MapCanvasMixin = CreateFromMixins(CallbackRegistryMixin)`. \
         The CreateFromMixins shallow-copies CallbackRegistryMixin's methods (OnLoad, \
         GenerateCallbackEvents, RegisterCallback, TriggerEvent, etc) so the canvas inherits \
         the cross-frame event bus pattern. Consumed by `mixin=\"MapCanvasMixin\"` on \
         MapCanvasFrameTemplate (Blizzard_MapCanvas.xml:52)"
    );

    let onload_kind: String = env
        .eval("return type(MapCanvasMixin.OnLoad)")
        .expect("MapCanvasMixin.OnLoad type probe succeeds");
    assert_eq!(
        onload_kind, "function",
        "MapCanvasMixin.OnLoad must be a function — the canvas's lifecycle entry point \
         (chains CallbackRegistryMixin OnLoad, initializes pin pools / data providers / \
         frame-levels manager / area-trigger registry / pin nudging dirty flags / \
         debug-area-trigger pool / global click handlers / cursor handlers / mask textures)"
    );

    let trigger_event_kind: String = env
        .eval("return type(MapCanvasMixin.TriggerEvent)")
        .expect("MapCanvasMixin.TriggerEvent type probe succeeds");
    assert_eq!(
        trigger_event_kind, "function",
        "MapCanvasMixin.TriggerEvent must be a function — inherited from \
         CallbackRegistryMixin via the CreateFromMixins shallow copy. Proves the inheritance \
         chain landed: data providers / pins fire events on the canvas via this method, and \
         consumers (like Blizzard_WorldMap) RegisterCallback to hook them"
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_mixin_carries_full_method_surface(env: &WowLuaEnv) {

    let method_count = count_mixin_methods(&env, "MapCanvasMixin");
    assert!(
        method_count >= 123,
        "MapCanvasMixin must carry at least 123 own methods (the count of \
         `function MapCanvasMixin:...` declarations in Blizzard_MapCanvas.lua). Got \
         {method_count}. The actual Lua-runtime count may exceed 123 because \
         CreateFromMixins(CallbackRegistryMixin) pre-seeds the table with 5+ inherited \
         methods (OnLoad / RegisterCallback / TriggerEvent / etc)"
    );

    assert_mixin_methods_present(
        &env,
        "MapCanvasMixin",
        &[
            "OnUpdate",
            "SetMapID",
            "GetMapID",
            "AddDataProvider",
            "RemoveDataProvider",
            "ZoomIn",
            "ZoomOut",
            "ResetZoom",
            "PanTo",
            "PanAndZoomTo",
            "GetCanvasScale",
            "GetCanvasZoomPercent",
            "GetGlobalPosition",
            "GetNormalizedCursorPosition",
            "AddCanvasClickHandler",
            "RemoveCanvasClickHandler",
            "GetPinFrameLevelsManager",
            "AcquireAreaTrigger",
            "AddMaskableTexture",
            "RefreshAll",
        ],
        "covers a canonical slice of the canvas API surface (lifecycle, map ID, data \
         providers, zoom, pan, coordinate space, click handlers, frame-level allocator, \
         area triggers, mask textures, refresh)",
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_scroll_controller_mixin(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasScrollControllerMixin)")
        .expect("MapCanvasScrollControllerMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasScrollControllerMixin must publish at `_G` as a table — declared at \
         MapCanvas_ScrollContainerMixin.lua:1. Consumed by \
         `mixin=\"MapCanvasScrollControllerMixin\"` on MapCanvasFrameScrollContainerTemplate \
         (Blizzard_MapCanvas.xml:21), the ScrollFrame that wraps the inner Canvas frame and \
         drives mouse-wheel zoom + click-and-drag pan + momentum + zoom-target lerp"
    );

    let method_count = count_mixin_methods(&env, "MapCanvasScrollControllerMixin");
    assert!(
        method_count >= 76,
        "MapCanvasScrollControllerMixin must carry at least 76 methods (the count of \
         `function MapCanvasScrollControllerMixin:...` declarations in \
         MapCanvas_ScrollContainerMixin.lua). Got {method_count}. Drives the full pan / \
         zoom / mouse / scroll / cursor / clicks state machine"
    );

    assert_mixin_methods_present(
        &env,
        "MapCanvasScrollControllerMixin",
        &[
            "OnLoad",
            "OnHide",
            "OnMouseUp",
            "OnMouseDown",
            "OnMouseWheel",
            "OnUpdate",
            "GetCursorPosition",
            "ZoomIn",
            "ZoomOut",
            "SetPanTarget",
        ],
        "wired to the ScrollFrame's XML script handlers (OnLoad / OnHide / OnMouseUp / \
         OnMouseDown / OnMouseWheel / OnUpdate at Blizzard_MapCanvas.xml:43-49) or called \
         by the outer MapCanvasMixin to delegate pan / zoom",
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_pin_frame_levels_manager_mixin(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasPinFrameLevelsManagerMixin)")
        .expect("MapCanvasPinFrameLevelsManagerMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasPinFrameLevelsManagerMixin must publish at `_G` as a table — declared at \
         MapCanvas_PinFrameLevelsManager.lua:1. Tracks the contiguous frame-level allocator \
         (default range 2000..2000, expandable in either direction up to MAX_FRAME_LEVEL=9000 \
         or down to MIN_FRAME_LEVEL=0). Each map-pin template gets a named frame-level type \
         (PIN_FRAME_LEVEL_QUEST, PIN_FRAME_LEVEL_VIGNETTE, etc) registered via AddFrameLevel \
         / InsertFrameLevelAbove / InsertFrameLevelBelow"
    );

    for method in MAP_CANVAS_PIN_FRAME_LEVELS_MANAGER_METHODS {
        let method_kind: String = env
            .eval(&format!(
                "return type(MapCanvasPinFrameLevelsManagerMixin.{method})"
            ))
            .unwrap_or_else(|err| {
                panic!("MapCanvasPinFrameLevelsManagerMixin.{method} probe failed: {err}")
            });
        assert_eq!(
            method_kind, "function",
            "MapCanvasPinFrameLevelsManagerMixin.{method} must be a function — covers the \
             11-method allocator surface (Initialize seeds the default range, \
             ValidateContiguous walks the range looking for gaps, AddDefinition slots a new \
             range above or below the default and shifts neighbors, AddFrameLevel / \
             InsertFrameLevelAbove / InsertFrameLevelBelow are the public entry-points, \
             SetOverride / ClearOverride redirect a frame-level type to another's range, \
             GetFrameLevelStart / GetFrameLevelRange / GetValidFrameLevel are the lookup \
             paths consumed by pin Init/OnAcquired)"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_data_provider_mixin(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasDataProviderMixin)")
        .expect("MapCanvasDataProviderMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasDataProviderMixin must publish at `_G` as a table — declared at \
         MapCanvas_DataProviderBase.lua:2. The base mixin every map data provider \
         (Blizzard_SharedMapDataProviders + per-map providers in Blizzard_WorldMap / \
         Blizzard_FlightMap / Blizzard_BattlefieldMap) extends via CreateFromMixins. \
         Provides the canvas-binding API (OnAdded / OnRemoved / RefreshAllData / \
         RegisterEvent / UnregisterEvent / GetMap) so consumer providers can plug into the \
         MapCanvas event flow"
    );

    let method_count = count_mixin_methods(&env, "MapCanvasDataProviderMixin");
    assert!(
        method_count >= 23,
        "MapCanvasDataProviderMixin must carry at least 23 methods (the count of \
         `function MapCanvasDataProviderMixin:...` declarations in \
         MapCanvas_DataProviderBase.lua). Got {method_count}"
    );

    assert_mixin_methods_present(
        &env,
        "MapCanvasDataProviderMixin",
        &[
            "OnAdded",
            "OnRemoved",
            "OnShow",
            "OnHide",
            "RefreshAllData",
            "GetMap",
            "RegisterEvent",
            "UnregisterEvent",
            "OnEvent",
        ],
        "part of the canonical data-provider lifecycle / event-binding contract",
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_cvar_data_provider_mixin_inheriting_base(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(CVarMapCanvasDataProviderMixin)")
        .expect("CVarMapCanvasDataProviderMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "CVarMapCanvasDataProviderMixin must publish at `_G` as a table — declared at \
         MapCanvas_DataProviderBase.lua:165 as \
         `CreateFromMixins(MapCanvasDataProviderMixin)`. The CVar-driven variant shows / \
         hides the data provider based on a CVar (e.g. showQuestObjectives, \
         showMapPlayerLocation). The CreateFromMixins shallow-copy carries the base \
         data-provider surface forward, then OnShow/OnHide/OnEvent override the lifecycle \
         to gate on the CVar value"
    );

    for method in CVAR_DATA_PROVIDER_METHODS {
        let method_kind: String = env
            .eval(&format!(
                "return type(CVarMapCanvasDataProviderMixin.{method})"
            ))
            .unwrap_or_else(|err| {
                panic!("CVarMapCanvasDataProviderMixin.{method} probe failed: {err}")
            });
        assert_eq!(
            method_kind, "function",
            "CVarMapCanvasDataProviderMixin.{method} must be a function — Init carries the \
             CVar-name registration, IsCVarSet reads GetCVarBool, OnShow/OnHide/OnEvent \
             dispatch RefreshAllData when the CVar flips. Hooks the CVAR_UPDATE event so \
             external CVar mutations propagate"
        );
    }

    let inherits_base: bool = env
        .eval("return type(CVarMapCanvasDataProviderMixin.RefreshAllData) == 'function'")
        .expect("CVarMapCanvasDataProviderMixin.RefreshAllData probe succeeds");
    assert!(
        inherits_base,
        "CVarMapCanvasDataProviderMixin.RefreshAllData must inherit from \
         MapCanvasDataProviderMixin via CreateFromMixins shallow-copy. Proves the inheritance \
         chain landed: the CVar variant gets the base provider's RefreshAllData / GetMap / \
         RegisterEvent surface for free"
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_pin_mixin_inheriting_taggable_object(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasPinMixin)")
        .expect("MapCanvasPinMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasPinMixin must publish at `_G` as a table — declared at \
         MapCanvas_DataProviderBase.lua:193 as `CreateFromMixins(TaggableObjectMixin)`. \
         The base mixin every map pin extends; provides position / display ID / tooltip \
         / template-type / pin-collision / nudging / suppression API consumed by every \
         per-pin template across the WorldMap / FlightMap / BattlefieldMap data providers"
    );

    let method_count = count_mixin_methods(&env, "MapCanvasPinMixin");
    assert!(
        method_count >= 72,
        "MapCanvasPinMixin must carry at least 72 own methods (the count of \
         `function MapCanvasPinMixin:...` declarations in MapCanvas_DataProviderBase.lua). \
         Got {method_count}. The inherited TaggableObjectMixin methods (AddTag / HasTag / \
         RemoveTag / EnumerateTags) lift the count further at runtime"
    );

    assert_mixin_methods_present(
        &env,
        "MapCanvasPinMixin",
        &[
            "OnLoad",
            "OnAcquired",
            "OnReleased",
            "SetPosition",
            "GetPosition",
            "GetMap",
            "PanTo",
            "PanAndZoomTo",
            "ApplyFrameLevel",
            "GetGlobalPosition",
        ],
        "covers the canonical pin lifecycle (OnLoad/OnAcquired/OnReleased), positioning \
         (SetPosition/GetPosition/GetGlobalPosition), camera-routing (PanTo/PanAndZoomTo \
         delegate to the ScrollContainer), parent map binding (GetMap), frame-level \
         allocation (ApplyFrameLevel calls into MapCanvasPinFrameLevelsManagerMixin)",
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_detail_layer_mixin(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(MapCanvasDetailLayerMixin)")
        .expect("MapCanvasDetailLayerMixin type probe succeeds");
    assert_eq!(
        kind, "table",
        "MapCanvasDetailLayerMixin must publish at `_G` as a table — declared at \
         Blizzard_MapCanvasDetailLayer.lua:2. Consumed by `mixin=\"MapCanvasDetailLayerMixin\"` \
         on MapCanvasDetailLayerTemplate (Blizzard_MapCanvas.xml:7). Drives the per-layer \
         tile-pool acquisition + texture-load-group tracking + map-art-ID phasing for the \
         sliced detail-tile texture grid"
    );

    assert_mixin_methods_present(
        &env,
        "MapCanvasDetailLayerMixin",
        MAP_CANVAS_DETAIL_LAYER_METHODS,
        "covers the 11-method surface (OnLoad / OnUpdate XML script hooks at xml:9-10, \
         SetMapAndLayer dispatches RefreshDetailTiles, IsFullyLoaded checks textureLoadGroup, \
         SetLayerAlpha / GetLayerAlpha / SetGlobalAlpha / GetGlobalAlpha drive the dual alpha \
         multiply, RefreshDetailTiles re-acquires the tile pool, RefreshAlpha gates on \
         isWaitingForLoad)",
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_publishes_squared_distance_free_function(env: &WowLuaEnv) {

    let kind: String = env
        .eval("return type(SquaredDistanceBetweenPoints)")
        .expect("SquaredDistanceBetweenPoints type probe succeeds");
    assert_eq!(
        kind, "function",
        "SquaredDistanceBetweenPoints must publish at `_G` as a function — declared at \
         Blizzard_MapCanvas.lua:493 as a top-level (non-mixin-method) helper. Used by the \
         pin-nudging algorithm (CalculatePinNudging at line 500) to compute pairwise \
         pin-to-pin distances without paying the sqrt cost — comparing squared distances \
         is sufficient for the closeness test"
    );

    let result: f64 = env
        .eval("return SquaredDistanceBetweenPoints(0, 0, 3, 4)")
        .expect("SquaredDistanceBetweenPoints sample probe succeeds");
    assert_eq!(
        result, 25.0,
        "SquaredDistanceBetweenPoints(0, 0, 3, 4) must equal 25 — the canonical 3-4-5 \
         right triangle has squared hypotenuse 9 + 16 = 25. Verifies the function performs \
         the actual squared-distance math (dx*dx + dy*dy) rather than e.g. accidentally \
         returning the unsquared sum"
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_constants_local_to_pin_frame_levels_module(env: &WowLuaEnv) {

    for name in [
        "MAP_CANVAS_PIN_FRAME_LEVEL_DEFAULT",
        "MAX_FRAME_LEVEL",
        "MIN_FRAME_LEVEL",
    ] {
        let kind: String = env
            .eval(&format!("return type({name})"))
            .unwrap_or_else(|err| panic!("{name} type probe failed: {err}"));
        assert_eq!(
            kind, "nil",
            "{name} must remain unexposed — declared at \
             MapCanvas_PinFrameLevelsManager.lua:3-5 as `local` constants (file-scoped). \
             The frame-level manager owns the 0..9000 range allocator privately; the bounds \
             only matter inside the manager's add / insert / validate methods. Other addons \
             that probe `_G` would see nil"
        );
    }
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_world_map_frame_inherits_canvas_template(env: &WowLuaEnv) {

    let world_map_kind: String = env
        .eval("return type(WorldMapFrame)")
        .expect("WorldMapFrame type probe succeeds");
    assert_eq!(
        world_map_kind, "table",
        "WorldMapFrame must publish at `_G` as a frame — created by Blizzard_WorldMap.xml's \
         `<Frame name=\"WorldMapFrame\" inherits=\"MapCanvasFrameTemplate\">`. The fact that \
         WorldMapFrame instantiates without error proves Blizzard_MapCanvas.xml's \
         `MapCanvasFrameTemplate` (and its embedded MapCanvasFrameScrollContainerTemplate, \
         registered via the same XML parse) populated the simulator's template registry. \
         If any of those virtual templates failed to register, Blizzard_WorldMap.xml would \
         fail to instantiate and either omit WorldMapFrame from `_G` or emit a Lua error \
         during load"
    );

    let scroll_container_kind: String = env
        .eval("return type(WorldMapFrame.ScrollContainer)")
        .expect("WorldMapFrame.ScrollContainer probe succeeds");
    assert_eq!(
        scroll_container_kind, "table",
        "WorldMapFrame.ScrollContainer must resolve to the embedded ScrollFrame child — \
         MapCanvasFrameTemplate (Blizzard_MapCanvas.xml:52) declares a child Frame block \
         that inherits MapCanvasFrameScrollContainerTemplate (xml:21) with \
         parentKey=\"ScrollContainer\". A live ScrollContainer reference proves the nested \
         virtual-template inheritance chain (MapCanvasFrameTemplate → \
         MapCanvasFrameScrollContainerTemplate) wired up correctly during XML parse"
    );
}
}

prefork_full_ui_case! {
fn blizzard_map_canvas_pin_frame_levels_manager_default_range_seeds_at_2000(env: &WowLuaEnv) {

    let start: i64 = env
        .eval(
            "local mgr = CreateFromMixins(MapCanvasPinFrameLevelsManagerMixin) \
             mgr:Initialize() \
             return mgr:GetFrameLevelStart('PIN_FRAME_LEVEL_DEFAULT')",
        )
        .expect("PIN_FRAME_LEVEL_DEFAULT start probe succeeds");
    assert_eq!(
        start, 2000,
        "Initialize must seed PIN_FRAME_LEVEL_DEFAULT.startLevel = 2000 — the \
         `MAP_CANVAS_PIN_FRAME_LEVEL_DEFAULT` local constant at \
         MapCanvas_PinFrameLevelsManager.lua:3. The default range gives the allocator room \
         to grow downward (towards 0) for below-default frame-level types AND upward \
         (towards 9000) for above-default types"
    );

    let range: i64 = env
        .eval(
            "local mgr = CreateFromMixins(MapCanvasPinFrameLevelsManagerMixin) \
             mgr:Initialize() \
             return mgr:GetFrameLevelRange('PIN_FRAME_LEVEL_DEFAULT')",
        )
        .expect("PIN_FRAME_LEVEL_DEFAULT range probe succeeds");
    assert_eq!(
        range, 1,
        "Initialize must seed PIN_FRAME_LEVEL_DEFAULT.range = 1 — the default frame-level \
         type holds a single slot (start = 2000, end = 2000). Sub-ranges expand the \
         allocator on either side, but the default itself stays minimal"
    );
}
}

// The 23-addon Wrath cache ships no Blizzard_MapCanvas directory, so the
// pinned MapCanvas TOC facts describe no file that profile can read.
#[cfg(feature = "client-wrath")]
#[test]
fn blizzard_map_canvas_toc_is_absent_from_wrath_cache() {
    let dir = map_canvas_dir();
    assert!(
        !dir.is_dir(),
        "the Wrath cache must not contain Blizzard_MapCanvas"
    );
    assert!(find_toc_file(&dir).is_none());
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_world_map_navigates_pinned_children() {
    let env = crate::common::forever_game_env();
    env.exec(r#"
        ToggleWorldMap()
        for _, row in ipairs({{1436, 2165, 8067822}, {1453, 2146, 8038833}, {1429, 2153, 8061958}}) do
            WorldMapFrame:SetMapID(row[1])
            local scroll = WorldMapFrame:GetCanvasContainer()
            local child = WorldMapFrame:GetCanvas()
            assert(WorldMapFrame:GetMapID() == row[1])
            assert(C_Map.GetMapArtID(row[1]) == row[2])
            local tiles = C_Map.GetMapArtLayerTextures(row[1], 1)
            assert(#tiles == 12 and tiles[1] == row[3])
            assert(child:GetWidth() == 1002 and child:GetHeight() == 668)
            assert(#scroll.zoomLevels > 1 and scroll.baseScale > 0)
        end
    "#).unwrap();
    assert_forever_map_errors_are_empty(&env);
}
