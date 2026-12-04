#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]
//! `C_Map.CloseWorldMapInteraction` ends the supplied `WorldMap` player
//! interaction. Original consumer: `WorldMapMixin:OnHide` (Blizzard_WorldMap.lua)
//! calls it whenever the world map closes, here through `ToggleWorldMap`.

use wow_ui_sim::lua_api::WowLuaEnv;

const MAP_SESSION: &str = r#"
local closeMap = ...
A_Admin.OpenWorldMapInteraction()
OpenWorldMap(84)
if closeMap then ToggleWorldMap() end
local worldMap = Enum.PlayerInteractionType.WorldMap
return WorldMapFrame:IsShown(), C_PlayerInteractionManager.IsInteractingWithNpcOfType(worldMap)
"#;

fn map_session(env: &WowLuaEnv, close_map: bool) -> (bool, bool) {
    let chunk = format!("return (function(...) {MAP_SESSION} end)({close_map})");
    env.eval(&chunk).expect("the original world map should open")
}

fn assert_closing_the_map_ends_the_interaction(env: &WowLuaEnv) {
    assert_eq!(map_session(env, false), (true, true));
    assert_eq!(map_session(env, true), (false, false));
}

const OPEN_MAPS: &str = r#"
local map = WorldMapFrame
if map:IsShown() then ToggleWorldMap() end
local events = {}
local handle = EventRegistry:RegisterFrameEventAndCallbackWithHandle("WORLD_MAP_OPEN", function(_, mapID)
    events[#events + 1] = mapID or false
end, {})
for index, mapID in ipairs({947, 2248}) do
    assert(select('#', C_Map.OpenWorldMap(mapID)) == 0)
    assert(map:IsShown() and map:GetMapID() == mapID, 'World map must select ' .. mapID)
    assert(events[index] == mapID, 'WORLD_MAP_OPEN must carry the selected map')
end
assert(select('#', C_Map.OpenWorldMap()) == 0)
assert(map:IsShown() and map:GetMapID() == 2248)
assert(events[3] == false and #events == 3, 'omitted map ID must publish nil')
handle:Unregister()
ToggleWorldMap()
"#;

const OPEN_MAP_POLICY: &str = r#"
local map = WorldMapFrame
local denied = {}
local handle = EventRegistry:RegisterFrameEventAndCallbackWithHandle("ADDON_ACTION_BLOCKED", function(_, addon, operation)
    denied[#denied + 1] = {addon, operation}
end, {})
A_Admin.SetInCombat(false)
WorldMapOpenRestrictionProbe(947)
assert(map:IsShown() and map:GetMapID() == 947)
A_Admin.SetInCombat(true)
WorldMapOpenRestrictionProbe(2248)
assert(map:GetMapID() == 947 and #denied == 1)
assert(denied[1][1] == 'WorldMapOpenRestrictionProbe')
assert(denied[1][2] == 'C_Map.OpenWorldMap()')
A_Admin.SetInCombat(false)
WorldMapOpenRestrictionProbe(2248)
assert(map:GetMapID() == 2248 and #denied == 1)
handle:Unregister()
ToggleWorldMap()
"#;

fn load_open_map_probe(env: &WowLuaEnv) {
    let temp = tempfile::tempdir().unwrap();
    let addon = temp.path().join("WorldMapOpenRestrictionProbe");
    std::fs::create_dir(&addon).unwrap();
    let toc = addon.join("WorldMapOpenRestrictionProbe.toc");
    std::fs::write(&toc, "## Title: WorldMapOpenRestrictionProbe\nprobe.lua\n").unwrap();
    std::fs::write(addon.join("probe.lua"), "function WorldMapOpenRestrictionProbe(id) return C_Map.OpenWorldMap(id) end").unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load map request probe");
}

fn assert_original_map_requests(env: &WowLuaEnv) {
    env.exec(OPEN_MAPS).expect("original WorldMap must handle the open event");
    load_open_map_probe(env);
    env.exec(OPEN_MAP_POLICY).expect("protected map requests preserve combat policy");
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn open_world_map_selects_requested_pages(env: &WowLuaEnv) {
    assert_original_map_requests(env);
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_open_world_map_selects_requested_pages() {
    crate::common::with_timeout(120, || {
        let env = crate::common::forever_game_env();
        assert_original_map_requests(&env);
    });
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn closing_the_world_map_ends_the_map_interaction(env: &WowLuaEnv) {
    assert_closing_the_map_ends_the_interaction(env);
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_closing_the_world_map_ends_the_map_interaction() {
    crate::common::with_timeout(120, || {
        let env = crate::common::forever_game_env();
        assert_closing_the_map_ends_the_interaction(&env);
    });
}

const WAYPOINT_PINS: &str = r#"
A_Admin.SetMapNavigationWaypoint(84, 0.25, 0.75, "Take the tram")
A_Admin.SetMapNavigationWaypoint(85, 0.625, 0.375, "Take the zeppelin")
local template = "SuperTrackWaypointPinTemplate"
local function observe(mapID, expectedX, expectedY, expectedText)
    OpenWorldMap(mapID)
    assert(WorldMapFrame:GetMapID() == mapID, "wrong world-map page")
    local pin = WorldMapFrame:EnumeratePinsByTemplate(template)()
    if not expectedText then
        assert(not pin, "cleared map still has a waypoint pin")
        return
    end
    assert(pin, "supplied route did not appear on the original map")
    assert(WorldMapFrame:GetNumActivePinsByTemplate(template) == 1)
    local x, y = pin:GetPosition()
    assert(x == expectedX and y == expectedY and pin.waypointText == expectedText,
        "waypoint pin must use the selected map's coordinates and description")
end
observe(84, 0.25, 0.75, "Take the tram")
observe(85, 0.625, 0.375, "Take the zeppelin")
A_Admin.SetMapNavigationWaypoint(84, nil)
observe(84)
observe(85, 0.625, 0.375, "Take the zeppelin")
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_map_pins_use_supplied_navigation_waypoints(env: &WowLuaEnv) {
    env.exec(WAYPOINT_PINS).expect("original super-tracked waypoint pins");
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_map_pins_use_supplied_navigation_waypoints() {
    crate::common::with_timeout(120, || {
        crate::common::forever_game_env().exec(WAYPOINT_PINS)
            .expect("original super-tracked waypoint pins");
    });
}

const GRAVEYARD_PINS: &str = r#"
A_Admin.SetPlayerHealth(0, 100)
RepopMe()
A_Admin.SetCemeterySelectionAvailable(true)
local template = "SelectableGraveyardPinTemplate"
local function supply(map, id, x, y, name, selectable)
    A_Admin.SetMapGraveyards({mapID=map, graveyards={{graveyardID=id,
        areaPoiID=id, x=x, y=y, name=name, textureIndex=0, isGraveyardSelectable=selectable}}})
end
local function observe(id, x, y, name, selectable)
    local pin = WorldMapFrame:EnumeratePinsByTemplate(template)()
    assert(pin, "supplied cemetery did not appear on the original map")
    assert(WorldMapFrame:GetNumActivePinsByTemplate(template) == 1)
    local actualX, actualY = pin:GetPosition()
    assert(actualX == x and actualY == y and pin.name == name,
        "wrong graveyard name or location")
    assert(pin.graveyardID == id and pin.isGraveyardSelectable == selectable,
        "wrong graveyard identity or selection state")
end
supply(84, 71, 0.125, 0.5, "West cemetery", true)
supply(85, 93, 0.75, 0.25, "East cemetery", false)
OpenWorldMap(84)
observe(71, 0.125, 0.5, "West cemetery", true)
OpenWorldMap(85)
observe(93, 0.75, 0.25, "East cemetery", false)
A_Admin.SetMapGraveyards({mapID=85, graveyards={}})
assert(WorldMapFrame:GetNumActivePinsByTemplate(template) == 0, "stale cemetery pins")
OpenWorldMap(84)
observe(71, 0.125, 0.5, "West cemetery", true)
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_map_pins_use_supplied_graveyard_list(env: &WowLuaEnv) {
    env.exec(GRAVEYARD_PINS).expect("original selectable graveyard pins");
}
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_map_pins_use_supplied_graveyard_list() {
    crate::common::with_timeout(120, || {
        crate::common::forever_game_env().exec(GRAVEYARD_PINS)
            .expect("original selectable graveyard pins");
    });
}
