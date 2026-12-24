use wow_ui_sim::lua_api::WowLuaEnv;

/// Two maps that the client knows: a zone and Stormwind City.
const ZONE_MAP: i32 = if cfg!(client_map_tables) {
    1429
} else if cfg!(feature = "client-mists") {
    37
} else {
    2248
};
const CITY_MAP: i32 = if cfg!(client_map_tables) { 1453 } else { 84 };

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "TEST_ZONE_MAP={ZONE_MAP}; TEST_CITY_MAP={CITY_MAP}"
    ))
    .unwrap();
    env
}

#[test]
fn patch_8_0_1_world_position_requires_a_real_projection() {
    let env = env();
    let published: bool = env
        .eval("return type(rawget(C_Map, 'GetMapPosFromWorldPos')) == 'function'")
        .unwrap();
    assert!(
        published,
        "inverse projection has no raw-published implementation"
    );
    let count: i32 = env
        .eval("return select('#', C_Map.GetMapPosFromWorldPos(42, {x=0,y=400}, TEST_ZONE_MAP))")
        .unwrap();
    assert_eq!(count, 0);
}

// Explicit world-rectangle fixtures, not native map geography parity.

#[test]
fn patch_8_0_1_map_position_to_world_prefers_explicit_rectangle() {
    let env = env();
    env.state().borrow_mut().map_world_rects.insert(
        ZONE_MAP,
        wow_ui_sim::c_api::map_world_coordinates::MapWorldRect {
            continent_id: 42,
            left: -200.0,
            right: 600.0,
            top: 100.0,
            bottom: 500.0,
        },
    );
    let (continent_id, x, y): (i32, f64, f64) = env
        .eval(
            r#"
            local id, worldPos = C_Map.GetWorldPosFromMapPos(TEST_ZONE_MAP, {x=0.25, y=0.75})
            local x, y = worldPos:GetXY()
            return id, x, y
            "#,
        )
        .unwrap();

    assert_eq!(continent_id, 42);
    assert_eq!(x, 0.0);
    assert_eq!(y, 400.0);
    let outside_count: i32 = env
        .eval("return select('#', C_Map.GetWorldPosFromMapPos(TEST_ZONE_MAP, {x=1.01, y=0.75}))")
        .unwrap();
    assert_eq!(outside_count, 0);
}

#[test]
fn patch_8_0_1_world_position_projects_into_explicit_map_rectangles() {
    let env = env();
    env.state().borrow_mut().map_world_rects.insert(
        ZONE_MAP,
        wow_ui_sim::c_api::map_world_coordinates::MapWorldRect {
            continent_id: 42,
            left: -200.0,
            right: 600.0,
            top: 100.0,
            bottom: 500.0,
        },
    );
    env.eval::<()>(
        r#"
        assert(type(rawget(C_Map, 'GetMapPosFromWorldPos')) == 'function')
        local id, point = C_Map.GetMapPosFromWorldPos(42, {x=0, y=400}, TEST_ZONE_MAP)
        assert(id == TEST_ZONE_MAP)
        local x, y = point:GetXY()
        assert(x == 0.25 and y == 0.75)
        local autoID, autoPoint = C_Map.GetMapPosFromWorldPos(42, {x=0, y=400})
        assert(autoID == id and autoPoint.x == x and autoPoint.y == y)
        local _, edge = C_Map.GetMapPosFromWorldPos(42, {x=600, y=100}, TEST_ZONE_MAP)
        assert(edge.x == 1 and edge.y == 0)
        assert(select('#', C_Map.GetMapPosFromWorldPos(43, {x=0,y=400}, TEST_ZONE_MAP)) == 0)
        assert(select('#', C_Map.GetMapPosFromWorldPos(42, {x=601,y=400}, TEST_ZONE_MAP)) == 0)
        assert(select('#', C_Map.GetMapPosFromWorldPos(42, {x=0,y=400}, TEST_CITY_MAP)) == 0)
        assert(not pcall(C_Map.GetMapPosFromWorldPos, 42, {x='bad',y=400}, TEST_ZONE_MAP))
        "#,
    )
    .unwrap();
    // Rectangle updates change output; no cached/fabricated map result.
    env.state()
        .borrow_mut()
        .map_world_rects
        .get_mut(&ZONE_MAP)
        .unwrap()
        .right = 200.0;
    let x: f64 = env
        .eval(
            "local _, p = C_Map.GetMapPosFromWorldPos(42, {x=0,y=400}, TEST_ZONE_MAP); return p.x",
        )
        .unwrap();
    assert_eq!(x, 0.5);
    let rectangle = env.state().borrow().map_world_rects[&ZONE_MAP];
    env.state()
        .borrow_mut()
        .map_world_rects
        .insert(CITY_MAP, rectangle);
    env.eval::<()>(
        r#"
        assert(select('#', C_Map.GetMapPosFromWorldPos(42, {x=0,y=400})) == 0)
        local id, p = C_Map.GetMapPosFromWorldPos(42, {x=0,y=400}, TEST_CITY_MAP)
        assert(id == TEST_CITY_MAP and p.x == 0.5)
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .map_world_rects
        .get_mut(&CITY_MAP)
        .unwrap()
        .left = 200.0;
    env.state()
        .borrow_mut()
        .map_world_rects
        .get_mut(&CITY_MAP)
        .unwrap()
        .right = -200.0;
    env.eval::<()>(
        r#"
        local id, p = C_Map.GetMapPosFromWorldPos(42, {x=100,y=400}, TEST_CITY_MAP)
        assert(id == TEST_CITY_MAP and p.x == 0.25)
        assert(select('#', C_Map.GetMapPosFromWorldPos(42, {x=0/0,y=400}, TEST_CITY_MAP)) == 0)
        assert(select('#', C_Map.GetMapPosFromWorldPos(42, {x=math.huge,y=400}, TEST_CITY_MAP)) == 0)
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .map_world_rects
        .get_mut(&CITY_MAP)
        .unwrap()
        .right = 200.0;
    let degenerate: i32 = env
        .eval("return select('#', C_Map.GetMapPosFromWorldPos(42, {x=200,y=400}, TEST_CITY_MAP))")
        .unwrap();
    assert_eq!(degenerate, 0);
    let other = env();
    let count: i32 = other
        .eval("return select('#', C_Map.GetMapPosFromWorldPos(42, {x=0,y=400}, TEST_ZONE_MAP))")
        .unwrap();
    assert_eq!(count, 0);
}
