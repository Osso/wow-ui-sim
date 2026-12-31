//! Tests for `C_Map` probes backed by `SimState.maps` +
//! `SimState.player_map_position`.

use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-wrath")]
use wow_ui_sim::lua_api::state::{MapChildRect, MapRect};

#[cfg(feature = "client-wowforever")]
fn load_forever_group_pin() -> WowLuaEnv {
    let cache = crate::common::blizzard_ui_dir();
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &cache,
        &["Blizzard_UIPanels_Game", "Blizzard_WorldMap"],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_SharedMapDataProviders")
    );
    env.exec(
        r#"
        local provider = CreateFromMixins(GroupMembersDataProviderMixin)
        provider.unitPinSizes = {player = 0, party = 16, raid = 16}
        TestGroupPin = WorldMapFrame:AcquirePin('GroupMembersPinTemplate', provider)
    "#,
    )
    .unwrap();
    env
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_group_pin_tracks_map_icon_visibility() {
    let env = load_forever_group_pin();
    for hide in [true, false, true] {
        env.state()
            .borrow_mut()
            .map_display_hide_icons
            .insert(STORMWIND, hide);
        env.exec(&format!(
            "WorldMapFrame.mapID = {STORMWIND}; TestGroupPin:OnMapChanged()"
        ))
        .unwrap();
        assert_eq!(
            env.eval::<bool>("return TestGroupPin:IsShown()").unwrap(),
            !hide
        );
    }
}

// Forever, Era and Anniversary read their own UiMap rows: same city and continent, other IDs.
const EASTERN_KINGDOMS: i32 = if cfg!(client_map_tables) { 1415 } else { 13 };
const STORMWIND: i32 = if cfg!(client_map_tables) { 1453 } else { 84 };
const DUN_MOROGH: i32 = if cfg!(client_map_tables) { 1426 } else { 27 };
const DEFAULT_MAP: i32 = if cfg!(feature = "client-wowforever") {
    1436
} else if wow_ui_sim::client_profile::ACTIVE.is_vanilla_client() {
    1429
} else if cfg!(feature = "client-mists") {
    37
} else {
    2248
};
/// Seeded player position on `DEFAULT_MAP`.
const START: (f64, f64) = if wow_ui_sim::client_profile::ACTIVE.starts_in_elwynn_forest() {
    (0.42, 0.65)
} else if cfg!(feature = "client-wowforever") {
    (0.533, 0.493)
} else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    (0.497, 0.472)
} else {
    (0.5, 0.5)
};

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_map_util_reads_shared_selection_after_two_changes() {
    let ui = crate::common::blizzard_ui_dir();
    let addons = wow_ui_sim::loader::discover_blizzard_addons_for_screen(
        &ui,
        wow_ui_sim::screen::ScreenKind::Game,
    );
    assert!(
        addons
            .iter()
            .any(|(name, _)| name == "Blizzard_FrameXMLUtil")
    );
    let env = env();
    let source =
        std::fs::read_to_string(ui.join("Blizzard_FrameXMLUtil/Mainline/MapUtil.lua")).unwrap();
    env.loader_env().exec(&source).unwrap();
    for id in [STORMWIND, DUN_MOROGH] {
        let selected: i32 = env
            .eval(&format!(
                "A_Admin.SetPlayerMap({id}); return MapUtil.GetDisplayableMapForPlayer()"
            ))
            .unwrap();
        assert_eq!(selected, id);
    }
}

#[cfg(feature = "client-wrath")]
fn seed_eastern_kingdoms_child_rects(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let parent = state
        .maps
        .get_mut(&EASTERN_KINGDOMS)
        .expect("Eastern Kingdoms must be in default_maps");
    parent.child_rects = vec![MapChildRect {
        map_id: STORMWIND,
        left: 0.40,
        right: 0.55,
        top: 0.60,
        bottom: 0.75,
    }];
}

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let position_map = if cfg!(client_map_tables) {
        DEFAULT_MAP
    } else {
        STORMWIND
    };
    env.exec(&format!("FIXTURE_EASTERN_KINGDOMS={EASTERN_KINGDOMS}; FIXTURE_STORMWIND={STORMWIND}; FIXTURE_DUN_MOROGH={DUN_MOROGH}; FIXTURE_PLAYER_POSITION_MAP={position_map}"))
        .unwrap();
    env
}

#[cfg(feature = "retail-12-1-0")]
fn seed_map_display_inputs(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    // Map 85 is a test-only catalog fixture, not a native metadata claim.
    let mut second_map = state.maps.get(&84).unwrap().clone();
    second_map.ui_map_id = 85;
    second_map.name = "Map 85 fixture".into();
    state.maps.insert(85, second_map);
    state.map_display_hide_icons.insert(84, true);
    state.map_display_hide_icons.insert(85, false);
}

#[cfg(feature = "retail-12-1-0")]
fn assert_map_display_bool(env: &WowLuaEnv, map_id: i32, expected: bool) {
    let (arity, kind, value): (i32, String, bool) = env
        .eval(&format!(
            r#"
            local function capture(...)
                return select('#', ...), type((...)), (...)
            end
            return capture(C_Map.GetMapDisplayInfo({map_id}))
            "#,
        ))
        .unwrap();
    assert_eq!(arity, 1, "map {map_id} must return exactly one value");
    assert_eq!(
        kind, "boolean",
        "map {map_id} must return a bool, not a DTO"
    );
    assert_eq!(value, expected, "map {map_id} supplied hideIcons");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_display_info_returns_one_supplied_bool() {
    let env = env();
    seed_map_display_inputs(&env);
    assert_map_display_bool(&env, 84, true);
    assert_map_display_bool(&env, 85, false);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_display_info_tracks_updates_with_map_and_environment_isolation() {
    let first = env();
    let second = env();
    seed_map_display_inputs(&first);
    seed_map_display_inputs(&second);
    assert_map_display_bool(&first, 84, true);
    assert_map_display_bool(&first, 85, false);

    first
        .state()
        .borrow_mut()
        .map_display_hide_icons
        .insert(84, false);
    assert_map_display_bool(&first, 84, false);
    assert_map_display_bool(&first, 85, false);
    assert_map_display_bool(&second, 84, true);
    assert_map_display_bool(&second, 85, false);

    first
        .state()
        .borrow_mut()
        .map_display_hide_icons
        .insert(85, true);
    assert_map_display_bool(&first, 84, false);
    assert_map_display_bool(&first, 85, true);
    assert_map_display_bool(&second, 84, true);
    assert_map_display_bool(&second, 85, false);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_display_info_absence_and_removal_return_zero_values_sim_input_policy() {
    let env = env();
    {
        let state = env.state().borrow();
        assert!(state.maps.contains_key(&84));
        assert!(state.map_display_hide_icons.is_empty());
    }
    // Missing supplied input is simulator policy, not native unknown-ID parity.
    let absent_arity: i32 = env
        .eval("return select('#', C_Map.GetMapDisplayInfo(84))")
        .unwrap();
    assert_eq!(
        absent_arity, 0,
        "no input must not return false or explicit nil"
    );

    seed_map_display_inputs(&env);
    assert_map_display_bool(&env, 84, true);
    assert_map_display_bool(&env, 85, false);
    env.state().borrow_mut().map_display_hide_icons.remove(&85);
    let removed_arity: i32 = env
        .eval("return select('#', C_Map.GetMapDisplayInfo(85))")
        .unwrap();
    assert_eq!(
        removed_arity, 0,
        "removed false input must return zero values"
    );
    assert_map_display_bool(&env, 84, true);
}

#[cfg(feature = "retail-12-1-0")]
fn seed_map_display_secret_env() -> WowLuaEnv {
    use rilua::LuaApiMut;
    use rilua::table_security::wrap_host_secret_number;

    let env = env();
    seed_map_display_inputs(&env);
    {
        let loader = env.loader_env();
        let mut lua = loader.rilua_mut();
        rilua::table_security::register_table_security(&mut lua)
            .expect("actual VM security helpers");
        let secret = wrap_host_secret_number(lua.state_mut(), 84.0);
        lua.state_mut().push(secret);
        let inserted = lua.set_global_val("MapDisplaySecret84", secret);
        lua.state_mut().pop();
        inserted.expect("root authentic host VM secret map ID");
    }
    env
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_display_info_untainted_secret_returns_one_supplied_bool() {
    let env = seed_map_display_secret_env();
    env.exec(
        r#"
        assert(issecure(), 'untainted caller')
        assert(issecretvalue(MapDisplaySecret84), 'authentic host VM secret')
        local function capture(...)
            assert(select('#', ...) == 1, 'exactly one result')
            local value = ...
            assert(type(value) == 'boolean' and value == true, 'supplied hideIcons')
        end
        capture(C_Map.GetMapDisplayInfo(MapDisplaySecret84))
        assert(issecretvalue(MapDisplaySecret84), 'wrapper stays secret')
        assert(issecure(), 'untainted caller preserved')
        "#,
    )
    .expect("AllowedWhenUntainted accepts authentic secret map ID");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_display_info_tainted_caller_accepts_ordinary_and_rejects_secret() {
    let env = seed_map_display_secret_env();
    env.exec(
        r#"
        assert(issecure(), 'secure parent')
        local parent_taint = debug.getstacktaint()
        local function addon()
            assert(debug.getstacktaint() == 'MapDisplayFixture', 'authentic addon taint')
            local function capture(...)
                assert(select('#', ...) == 1, 'ordinary ID returns exactly one result')
                local value = ...
                assert(type(value) == 'boolean' and value == true, 'supplied hideIcons')
            end
            capture(C_Map.GetMapDisplayInfo(84))
            assert(debug.getstacktaint() == 'MapDisplayFixture', 'ordinary query preserves taint')
            assert(issecretvalue(MapDisplaySecret84), 'authentic host VM secret')
            local ok = pcall(C_Map.GetMapDisplayInfo, MapDisplaySecret84)
            assert(not ok, 'tainted secret query must reject')
            assert(debug.getstacktaint() == 'MapDisplayFixture', 'rejection preserves taint')
            assert(issecretvalue(MapDisplaySecret84), 'wrapper stays secret')
        end
        debug.setobjecttaint(addon, 'MapDisplayFixture')
        assert(securecall(pcall, addon))
        assert(debug.getstacktaint() == parent_taint, 'parent taint restored')
        assert(issecure(), 'secure parent restored')
        assert(issecretvalue(MapDisplaySecret84), 'wrapper remains secret in parent')
        "#,
    )
    .expect("addon permits ordinary map ID but rejects authentic secret map ID");
}

#[test]
fn get_map_art_apis_share_generated_relation() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(
            r#"
            for _, entry in ipairs({
                { mapID = 947, artID = 2141, width = 1002, height = 668, tiles = 12 },
                { mapID = 1436, artID = 2165, width = 1002, height = 668, tiles = 12 },
                { mapID = 1463, artID = 2145, width = 512, height = 512, tiles = 1 },
            }) do
                assert(C_Map.GetMapArtID(entry.mapID) == entry.artID)
                local layer = C_Map.GetMapArtLayers(entry.mapID)[1]
                assert(layer.layerWidth == entry.width and layer.layerHeight == entry.height)
                assert(#C_Map.GetMapArtLayerTextures(entry.mapID, 1) == entry.tiles)
            end
            -- No 70707 UiMap row for the Retail map 2424; all published Camelot maps have art.
            assert(select('#', C_Map.GetMapArtID(2424)) == 0)
        "#,
        )
        .unwrap();
        return;
    }
    if wow_ui_sim::client_profile::ACTIVE.is_vanilla_client() {
        env.exec(
            r#"
            for _, entry in ipairs({
                { mapID = 947, artID = 970, width = 1002, height = 668, tiles = 12 },
                { mapID = 1429, artID = 1228, width = 1002, height = 668, tiles = 12 },
                { mapID = 1463, artID = 1278, width = 512, height = 512, tiles = 1 },
            }) do
                assert(C_Map.GetMapArtID(entry.mapID) == entry.artID)
                local layer = C_Map.GetMapArtLayers(entry.mapID)[1]
                assert(layer.layerWidth == entry.width and layer.layerHeight == entry.height)
                assert(#C_Map.GetMapArtLayerTextures(entry.mapID, 1) == entry.tiles)
                assert(C_Map.MapHasArt(entry.mapID))
            end
            -- The Era export has no Isle of Dorn.
            assert(select('#', C_Map.GetMapArtID(2248)) == 0)
            assert(not C_Map.MapHasArt(2248))
        "#,
        )
        .unwrap();
        return;
    }
    if cfg!(feature = "client-mists") {
        env.exec(
            r#"
            for map, art in pairs({ [37] = 41, [84] = 89 }) do
                assert(C_Map.GetMapArtID(map) == art and C_Map.MapHasArt(map))
                local layer = C_Map.GetMapArtLayers(map)[1]
                assert(layer.layerWidth == 1002 and layer.layerHeight == 668)
                assert(#C_Map.GetMapArtLayerTextures(map, 1) == 12)
            end
            -- The Mists Wintergrasp row has no record in the shared art.
            assert(C_Map.GetMapArtID(2104) == 0 and not C_Map.MapHasArt(2104))
            -- The Mists export has no Isle of Dorn.
            assert(select('#', C_Map.GetMapArtID(2248)) == 0 and not C_Map.MapHasArt(2248))
        "#,
        )
        .unwrap();
        return;
    }
    env.exec(
        r#"
        for _, entry in ipairs({
            { mapID = 947, artID = 970, width = 3840, height = 2560, tiles = 150 },
            { mapID = 2248, artID = 1833, width = 3840, height = 2560, tiles = 150 },
        }) do
            assert(C_Map.GetMapArtID(entry.mapID) == entry.artID)
            local layer = C_Map.GetMapArtLayers(entry.mapID)[1]
            assert(layer.layerWidth == entry.width and layer.layerHeight == entry.height)
            assert(#C_Map.GetMapArtLayerTextures(entry.mapID, 1) == entry.tiles)
        end
        assert(C_Map.GetMapArtID(2424) == 0)
        "#,
    )
    .expect("map-art APIs should use the generated UiMapXMapArt relation");
    if wow_ui_sim::client_profile::ACTIVE.uses_retail_model() {
        // Only in the UiMap table, not in SimState.maps.
        env.exec(
            r#"
            assert(C_Map.GetMapArtID(1813) == 1461)
            local layer = C_Map.GetMapArtLayers(1813)[1]
            assert(layer.layerWidth == 3840 and layer.layerHeight == 2560)
            assert(#C_Map.GetMapArtLayerTextures(1813, 1) == 150)
            "#,
        )
        .expect("the art of a map that SimState.maps does not list");
    }
}

#[test]
fn get_map_art_id_returns_nothing_for_unknown_map() {
    let env = env();
    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapArtID(999999))")
        .unwrap();
    assert_eq!(nret, 0);
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn get_map_art_help_text_position_reads_retail_uimap_records() {
    let env = env();
    let positions: (i32, i32, i32, i32, i32, i32) = env
        .eval(
            r#"
            return C_Map.GetMapArtHelpTextPosition(14),
                   C_Map.GetMapArtHelpTextPosition(62),
                   C_Map.GetMapArtHelpTextPosition(994),
                   C_Map.GetMapArtHelpTextPosition(1532),
                   C_Map.GetMapArtHelpTextPosition(1),
                   C_Map.GetMapArtHelpTextPosition(999999)
            "#,
        )
        .unwrap();
    assert_eq!(positions, (1, 1, 3, 4, 0, 0));
}

// Retail and PTR have all children of the client UiMap catalog; Wrath has only its listed maps.
#[cfg(feature = "retail-12-1-5")]
const MAP_CHILD_COUNTS: MapChildCounts = MapChildCounts {
    eastern_kingdoms: 55,
    azeroth_descendants: 1317,
    azeroth_zones: 186,
    stormwind: 3,
};
#[cfg(feature = "client-wowforever")]
const MAP_CHILD_COUNTS: MapChildCounts = MapChildCounts {
    eastern_kingdoms: 26,
    azeroth_descendants: 56,
    azeroth_zones: 50,
    stormwind: 0,
};
#[cfg(all(client_map_tables, not(feature = "client-wowforever")))]
const MAP_CHILD_COUNTS: MapChildCounts = MapChildCounts {
    eastern_kingdoms: 25,
    azeroth_descendants: 51,
    azeroth_zones: 49,
    stormwind: 0,
};
#[cfg(feature = "client-mists")]
const MAP_CHILD_COUNTS: MapChildCounts = MapChildCounts {
    eastern_kingdoms: 37,
    azeroth_descendants: 477,
    azeroth_zones: 106,
    stormwind: 3,
};
#[cfg(not(any(feature = "retail-12-1-5", client_ui_map_table)))]
const MAP_CHILD_COUNTS: MapChildCounts = MapChildCounts {
    eastern_kingdoms: 5,
    azeroth_descendants: 6,
    azeroth_zones: 5,
    stormwind: 0,
};

struct MapChildCounts {
    eastern_kingdoms: i32,
    azeroth_descendants: i32,
    azeroth_zones: i32,
    stormwind: i32,
}

const STORMWIND_CHILD_PROBE: &str = r#"
    local children = C_Map.GetMapChildrenInfo(FIXTURE_EASTERN_KINGDOMS)
    local allDirect = true
    local stormwind
    for _, child in ipairs(children) do
        allDirect = allDirect and child.parentMapID == FIXTURE_EASTERN_KINGDOMS
        if child.mapID == FIXTURE_STORMWIND then stormwind = child end
    end
    return #children, allDirect, stormwind.name, stormwind.mapType, stormwind.parentMapID
"#;

#[test]
fn get_map_children_info_returns_direct_children() {
    let env = env();
    let (count, all_direct, name, map_type, parent): (i32, bool, String, i32, i32) =
        env.eval(STORMWIND_CHILD_PROBE).unwrap();
    assert_eq!(count, MAP_CHILD_COUNTS.eastern_kingdoms);
    assert!(
        all_direct,
        "every direct child names Eastern Kingdoms as its parent"
    );
    assert_eq!(name, "Stormwind City");
    assert_eq!(map_type, 3, "Zone");
    assert_eq!(parent, EASTERN_KINGDOMS);
}

const DESCENDANT_PROBE: &str = r#"
    local function has(list, id)
        for _, child in ipairs(list) do
            if child.mapID == id then return true end
        end
        return false
    end
    local children = C_Map.GetMapChildrenInfo(947, nil, true)
    return #children, has(children, FIXTURE_EASTERN_KINGDOMS), has(children, FIXTURE_STORMWIND)
"#;

#[test]
fn get_map_children_info_with_all_descendants_walks_tree() {
    let env = env();
    let (count, has_continent, has_zone): (i32, bool, bool) = env.eval(DESCENDANT_PROBE).unwrap();
    assert_eq!(count, MAP_CHILD_COUNTS.azeroth_descendants);
    assert!(has_continent, "Azeroth → Eastern Kingdoms");
    assert!(has_zone, "Eastern Kingdoms → Stormwind");
}

#[test]
fn get_map_info_exposes_cosmic_parent_for_seeded_world_maps() {
    let env = env();
    if cfg!(client_map_tables) {
        let actual: (i32, i32, i32, i32, i32) = env.eval("return C_Map.GetMapInfo(947).mapType, C_Map.GetMapInfo(947).parentMapID, C_Map.GetMapInfo(1415).parentMapID, C_Map.GetMapInfo(1436).parentMapID, C_Map.GetMapInfo(1411).parentMapID").unwrap();
        assert_eq!(actual, (1, 0, 947, 1415, 1414));
        return;
    }
    if cfg!(feature = "client-mists") {
        let actual: (i32, i32, i32, i32) = env.eval("return C_Map.GetMapInfo(946).mapType, C_Map.GetMapInfo(947).parentMapID, C_Map.GetMapInfo(13).parentMapID, C_Map.GetMapInfo(37).parentMapID").unwrap();
        assert_eq!(actual, (0, 946, 947, 13));
        return;
    }
    let (cosmic_type, azeroth_parent, dorn_parent): (i32, i32, i32) = env
        .eval(
            r#"
            return C_Map.GetMapInfo(946).mapType,
                   C_Map.GetMapInfo(947).parentMapID,
                   C_Map.GetMapInfo(2248).parentMapID
            "#,
        )
        .unwrap();
    assert_eq!(cosmic_type, 0, "946 is the Cosmic map root (UiMap.db2)");
    assert_eq!(azeroth_parent, 946, "947 Azeroth hangs off Cosmic");
    assert_eq!(dorn_parent, 2274, "Isle of Dorn belongs to Khaz Algar");
}

const ZONE_FILTER_PROBE: &str = r#"
    local zones = C_Map.GetMapChildrenInfo(947, 3, true)
    local allZones, hasStormwind = true, false
    for _, zone in ipairs(zones) do
        allZones = allZones and zone.mapType == 3
        hasStormwind = hasStormwind or zone.mapID == FIXTURE_STORMWIND
    end
    return #zones, allZones, hasStormwind
"#;

#[test]
fn get_map_children_info_filters_by_map_type() {
    let env = env();
    // Zones only, with allDescendants=true, under Azeroth (947).
    let (count, all_zones, has_stormwind): (i32, bool, bool) = env.eval(ZONE_FILTER_PROBE).unwrap();
    assert_eq!(count, MAP_CHILD_COUNTS.azeroth_zones);
    assert!(all_zones, "the mapType filter keeps only Zones");
    assert!(has_stormwind);
}

#[test]
fn get_map_children_info_returns_empty_array_for_childless_map() {
    let env = env();
    let count: i32 = env
        .eval("return #C_Map.GetMapChildrenInfo(FIXTURE_STORMWIND)")
        .unwrap();
    assert_eq!(count, MAP_CHILD_COUNTS.stormwind);
    #[cfg(feature = "client-retail")]
    {
        let childless: i32 = env.eval("return #C_Map.GetMapChildrenInfo(225)").unwrap();
        assert_eq!(childless, 0, "The Stockade has no UiMap children");
    }
}

#[test]
fn get_map_children_info_returns_nothing_for_unknown_map() {
    let env = env();
    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapChildrenInfo(999999))")
        .unwrap();
    assert_eq!(nret, 0);
}

fn assert_player_position_component(actual: f64, expected: f64) {
    if cfg!(client_map_tables) {
        // Map-to-world-to-map round trip adds ordinary floating-point error.
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON);
    } else {
        assert_eq!(actual, expected);
    }
}

#[test]
fn get_player_map_position_returns_the_start_position() {
    let env = env();
    let (x, y): (f64, f64) = env
        .eval(
            r#"
            local pos = C_Map.GetPlayerMapPosition(FIXTURE_PLAYER_POSITION_MAP, "player")
            return pos.x, pos.y
            "#,
        )
        .unwrap();
    assert_player_position_component(x, START.0);
    assert_player_position_component(y, START.1);
}

#[test]
fn get_player_map_position_supports_get_xy() {
    let env = env();
    let (x, y): (f64, f64) = env
        .eval(
            r#"
            local pos = C_Map.GetPlayerMapPosition(FIXTURE_PLAYER_POSITION_MAP, "player")
            return pos:GetXY()
            "#,
        )
        .unwrap();
    assert_player_position_component(x, START.0);
    assert_player_position_component(y, START.1);
}

#[test]
fn get_player_map_position_reflects_sim_state_mutation() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        #[cfg(not(client_map_tables))]
        {
            state.player_map_position = (0.25, 0.75);
        }
        #[cfg(client_map_tables)]
        {
            state.player_world_position =
                wow_ui_sim::c_api::c_map::PlayerWorldPosition::from_map_position(
                    DEFAULT_MAP,
                    (0.25, 0.75),
                )
                .unwrap();
        }
    }

    let (x, y): (f64, f64) = env
        .eval(
            r#"
            local pos = C_Map.GetPlayerMapPosition(FIXTURE_PLAYER_POSITION_MAP, "player")
            return pos.x, pos.y
            "#,
        )
        .unwrap();
    assert_player_position_component(x, 0.25);
    assert_player_position_component(y, 0.75);
}

#[cfg(feature = "client-retail")]
#[test]
fn get_player_map_position_uses_independent_active_party_member_input() {
    use wow_ui_sim::c_api::c_map::UnitMapPosition;

    let env = env();
    env.exec("A_Admin.SetPartySize(2)").unwrap();
    {
        let mut state = env.state().borrow_mut();
        assert!(state.party_group_active);
        assert!(state.maps.contains_key(&2248));
        state.player_map_position = (0.4, 0.6);
        state.party_members[0].map_position = Some(UnitMapPosition {
            ui_map_id: 2248,
            position: (0.2, 0.8),
        });
        state.party_members[1].map_position = Some(UnitMapPosition {
            ui_map_id: 2248,
            position: (0.7, 0.3),
        });
    }

    env.exec(
        r#"
        local party1 = C_Map.GetPlayerMapPosition(2248, "party1")
        assert(party1 ~= nil, "active party1 position must be present")
        assert(party1.x == 0.2 and party1.y == 0.8)
        local x, y = party1:GetXY()
        assert(x == 0.2 and y == 0.8)
        local party2 = C_Map.GetPlayerMapPosition(2248, "party2")
        assert(party2 ~= nil, "active party2 position must be present")
        local x2, y2 = party2:GetXY()
        assert(party2.x == 0.7 and party2.y == 0.3)
        assert(x2 == 0.7 and y2 == 0.3)
        local player = C_Map.GetPlayerMapPosition(2248, "player")
        local px, py = player:GetXY()
        assert(px == 0.4 and py == 0.6)
        "#,
    )
    .unwrap();

    env.state().borrow_mut().party_members[0].map_position = Some(UnitMapPosition {
        ui_map_id: 2248,
        position: (0.1, 0.9),
    });
    env.exec(
        r#"
        local party1 = C_Map.GetPlayerMapPosition(2248, "party1")
        local x, y = party1:GetXY()
        assert(x == 0.1 and y == 0.9)
        local party2 = C_Map.GetPlayerMapPosition(2248, "party2")
        local x2, y2 = party2:GetXY()
        assert(x2 == 0.7 and y2 == 0.3)
        local player = C_Map.GetPlayerMapPosition(2248, "player")
        local px, py = player:GetXY()
        assert(px == 0.4 and py == 0.6)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn get_player_map_position_party_input_controls_and_roster_reset() {
    use wow_ui_sim::c_api::c_map::UnitMapPosition;

    let env = env();
    env.exec("A_Admin.SetPartySize(1)").unwrap();
    env.exec(
        r#"
        assert(C_Map.GetPlayerMapPosition(2248, "party1") == nil,
               "new party member has no position input")
        "#,
    )
    .unwrap();

    env.state().borrow_mut().party_members[0].map_position = Some(UnitMapPosition {
        ui_map_id: 2248,
        position: (0.2, 0.8),
    });
    env.exec(
        r#"
        local position = C_Map.GetPlayerMapPosition(2248, "party1")
        assert(position ~= nil and position.x == 0.2 and position.y == 0.8)
        assert(C_Map.GetMapInfo(84) ~= nil, "mismatched map must be known")
        assert(C_Map.GetPlayerMapPosition(84, "party1") == nil,
               "input for another known map is not projected")
        assert(C_Map.GetPlayerMapPosition(999999, "party1") == nil,
               "unknown map has no position")
        "#,
    )
    .unwrap();

    env.state().borrow_mut().party_group_active = false;
    env.exec(
        r#"
        assert(C_Map.GetPlayerMapPosition(2248, "party1") == nil,
               "inactive group does not expose populated position input")
        A_Admin.SetPartySize(1)
        assert(C_Map.GetPlayerMapPosition(2248, "party1") ~= nil)
        A_Admin.SetPartySize(0)
        assert(C_Map.GetPlayerMapPosition(2248, "party1") == nil,
               "removed slot has no position")
        A_Admin.SetPartySize(1)
        assert(C_Map.GetPlayerMapPosition(2248, "party1") == nil,
               "regrown slot must not retain old position input")
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert!(state.party_group_active);
    assert_eq!(state.party_members.len(), 1);
    assert!(state.party_members[0].map_position.is_none());
}

#[test]
fn get_player_map_position_returns_nil_for_unknown_map() {
    let env = env();
    let is_nil: bool = env
        .eval(r#"return C_Map.GetPlayerMapPosition(999999, "player") == nil"#)
        .unwrap();
    assert!(is_nil);
}

#[test]
fn get_player_map_position_returns_nil_for_non_player_unit() {
    let env = env();
    let is_nil: bool = env
        .eval(r#"return C_Map.GetPlayerMapPosition(84, "target") == nil"#)
        .unwrap();
    assert!(is_nil);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_resolves_child_inside_rect() {
    let env = env();
    seed_eastern_kingdoms_child_rects(&env);

    let (map_id, name): (i32, String) = env
        .eval(
            r#"
            local info = C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.475, 0.675)
            return info.mapID, info.name
            "#,
        )
        .unwrap();
    assert_eq!(map_id, STORMWIND);
    assert_eq!(name, "Stormwind City");
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_returns_nothing_outside_any_rect() {
    let env = env();
    seed_eastern_kingdoms_child_rects(&env);

    let nret: i32 = env
        .eval(
            "return select('#', C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.10, 0.10))",
        )
        .unwrap();
    assert_eq!(nret, 0);
}

#[test]
fn get_map_info_at_position_returns_nothing_for_unknown_map() {
    let env = env();
    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapInfoAtPosition(999999, 0.5, 0.5))")
        .unwrap();
    assert_eq!(nret, 0);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_returns_nothing_when_parent_has_no_rects() {
    let env = env();
    env.state()
        .borrow_mut()
        .maps
        .get_mut(&EASTERN_KINGDOMS)
        .unwrap()
        .child_rects
        .clear();

    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.5, 0.5))")
        .unwrap();
    assert_eq!(nret, 0);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_is_inclusive_at_rect_edges() {
    let env = env();
    seed_eastern_kingdoms_child_rects(&env);

    let (left_edge, right_edge, top_edge, bottom_edge): (i32, i32, i32, i32) = env
        .eval(
            r#"
            return C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.40, 0.65).mapID,
                   C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.55, 0.65).mapID,
                   C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.45, 0.60).mapID,
                   C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.45, 0.75).mapID
            "#,
        )
        .unwrap();
    assert_eq!(left_edge, STORMWIND);
    assert_eq!(right_edge, STORMWIND);
    assert_eq!(top_edge, STORMWIND);
    assert_eq!(bottom_edge, STORMWIND);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_picks_nearest_center_when_overlapping() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        let azeroth = state.maps.get_mut(&947).unwrap();
        azeroth.child_rects = vec![
            MapChildRect {
                map_id: EASTERN_KINGDOMS,
                left: 0.0,
                right: 1.0,
                top: 0.0,
                bottom: 1.0,
            },
            MapChildRect {
                map_id: STORMWIND,
                left: 0.5,
                right: 0.9,
                top: 0.5,
                bottom: 0.9,
            },
        ];
    }

    let picks: (i32, i32, i32) = env
        .eval(
            r#"
            local function at(value) return C_Map.GetMapInfoAtPosition(947, value, value).mapID end
            -- The last point is equally far from both centers: the first rect wins.
            return at(0.55), at(0.8), at(0.6)
            "#,
        )
        .unwrap();
    assert_eq!(picks, (EASTERN_KINGDOMS, STORMWIND, EASTERN_KINGDOMS));
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_info_at_position_skips_rect_pointing_to_unknown_child() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        let parent = state.maps.get_mut(&EASTERN_KINGDOMS).unwrap();
        parent.child_rects = vec![MapChildRect {
            map_id: 4242,
            left: 0.0,
            right: 1.0,
            top: 0.0,
            bottom: 1.0,
        }];
    }

    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapInfoAtPosition(FIXTURE_EASTERN_KINGDOMS, 0.5, 0.5))")
        .unwrap();
    assert_eq!(
        nret, 0,
        "A rect whose map_id is missing from state.maps must yield no return values"
    );
}

#[cfg(feature = "client-wrath")]
fn seed_stormwind_in_eastern_kingdoms_in_azeroth(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.maps.get_mut(&STORMWIND).unwrap().rect_on_parent = Some(MapRect {
        left: 0.40,
        right: 0.55,
        top: 0.60,
        bottom: 0.75,
    });
    state
        .maps
        .get_mut(&EASTERN_KINGDOMS)
        .unwrap()
        .rect_on_parent = Some(MapRect {
        left: 0.20,
        right: 0.40,
        top: 0.10,
        bottom: 0.50,
    });
}

#[test]
fn get_map_rect_on_map_returns_identity_for_same_map() {
    let env = env();
    let (l, r, t, b): (f64, f64, f64, f64) = env
        .eval("return C_Map.GetMapRectOnMap(FIXTURE_STORMWIND, FIXTURE_STORMWIND)")
        .unwrap();
    assert!((l - 0.0).abs() < 1e-9);
    assert!((r - 1.0).abs() < 1e-9);
    assert!((t - 0.0).abs() < 1e-9);
    assert!((b - 1.0).abs() < 1e-9);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_rect_on_map_returns_rect_on_direct_parent() {
    let env = env();
    seed_stormwind_in_eastern_kingdoms_in_azeroth(&env);

    let (l, r, t, b): (f64, f64, f64, f64) = env
        .eval("return C_Map.GetMapRectOnMap(FIXTURE_STORMWIND, FIXTURE_EASTERN_KINGDOMS)")
        .unwrap();
    assert!((l - 0.40).abs() < 1e-9);
    assert!((r - 0.55).abs() < 1e-9);
    assert!((t - 0.60).abs() < 1e-9);
    assert!((b - 0.75).abs() < 1e-9);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_rect_on_map_composes_rect_up_through_grandparent() {
    let env = env();
    seed_stormwind_in_eastern_kingdoms_in_azeroth(&env);

    let (l, r, t, b): (f64, f64, f64, f64) = env
        .eval("return C_Map.GetMapRectOnMap(FIXTURE_STORMWIND, 947)")
        .unwrap();
    let span_x = 0.40 - 0.20;
    let span_y = 0.50 - 0.10;
    let expected_l = 0.20 + 0.40 * span_x;
    let expected_r = 0.20 + 0.55 * span_x;
    let expected_t = 0.10 + 0.60 * span_y;
    let expected_b = 0.10 + 0.75 * span_y;
    assert!(
        (l - expected_l).abs() < 1e-9,
        "l: got {l}, want {expected_l}"
    );
    assert!(
        (r - expected_r).abs() < 1e-9,
        "r: got {r}, want {expected_r}"
    );
    assert!(
        (t - expected_t).abs() < 1e-9,
        "t: got {t}, want {expected_t}"
    );
    assert!(
        (b - expected_b).abs() < 1e-9,
        "b: got {b}, want {expected_b}"
    );
}

#[test]
fn get_map_rect_on_map_returns_zeros_when_top_is_not_an_ancestor() {
    let env = env();
    #[cfg(feature = "client-wrath")]
    seed_stormwind_in_eastern_kingdoms_in_azeroth(&env);

    let rect: (f64, f64, f64, f64) = env
        .eval("return C_Map.GetMapRectOnMap(FIXTURE_STORMWIND, FIXTURE_DUN_MOROGH)")
        .unwrap();
    assert_eq!(rect, (0.0, 0.0, 0.0, 0.0));
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_rect_on_map_returns_zeros_when_chain_link_missing_rect() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.maps.get_mut(&STORMWIND).unwrap().rect_on_parent = Some(MapRect {
            left: 0.4,
            right: 0.5,
            top: 0.6,
            bottom: 0.7,
        });
        state
            .maps
            .get_mut(&EASTERN_KINGDOMS)
            .unwrap()
            .rect_on_parent = None;
    }
    let rect: (f64, f64, f64, f64) = env
        .eval("return C_Map.GetMapRectOnMap(FIXTURE_STORMWIND, 947)")
        .unwrap();
    assert_eq!(rect, (0.0, 0.0, 0.0, 0.0));
}

#[test]
fn get_map_rect_on_map_returns_nothing_for_unknown_ui_map_id() {
    let env = env();
    let nret: i32 = env
        .eval("return select('#', C_Map.GetMapRectOnMap(999999, 947))")
        .unwrap();
    assert_eq!(nret, 0);
}

#[cfg(feature = "client-wrath")]
#[test]
fn get_map_rect_on_map_drives_get_map_center_on_map_helper() {
    let env = env();
    seed_stormwind_in_eastern_kingdoms_in_azeroth(&env);

    let (cx, cy): (f64, f64) = env
        .eval("return MapUtil.GetMapCenterOnMap(FIXTURE_STORMWIND, FIXTURE_EASTERN_KINGDOMS)")
        .unwrap();
    assert!((cx - (0.40 + (0.55 - 0.40) * 0.5)).abs() < 1e-9);
    assert!((cy - (0.60 + (0.75 - 0.60) * 0.5)).abs() < 1e-9);
}

#[test]
fn the_player_map_follows_the_host() {
    let env = env();
    let (before, after): (i32, i32) = env
        .eval(
            r#"
            local before = C_Map.GetBestMapForUnit('player')
            A_Admin.SetPlayerMap(FIXTURE_DUN_MOROGH)
            return before, C_Map.GetBestMapForUnit('player')
            "#,
        )
        .unwrap();
    assert_eq!(before, DEFAULT_MAP);
    assert_eq!(after, DUN_MOROGH);
}
