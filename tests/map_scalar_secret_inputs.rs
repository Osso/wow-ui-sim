//! Scalar map selectors: current secret acceptance and ordinary compatibility.
//! Known-map values come from simulator defaults, not native catalog claims.

use wow_ui_sim::lua_api::WowLuaEnv;

/// `UiMapXMapArt` rows of maps 1453 and 1436 in the export of each client.
const STORMWIND_ART: i32 = if cfg!(feature = "client-wowforever") {
    2146
} else {
    1267
};
const WESTFALL_ART: i32 = if cfg!(feature = "client-wowforever") {
    2165
} else {
    1240
};
const ART_RESULT: &str = "assert(type(value) == 'number' and value == 89, 'generated art ID')";
const INFO_RESULT: &str = r#"
    assert(type(value) == 'table', 'map details table')
    assert(value.mapID == 84, 'known UI map ID')
    assert(value.name == 'Stormwind City', 'seeded map name')
"#;

fn seed_scalar_map_env() -> WowLuaEnv {
    WowLuaEnv::new().expect("create real Lua environment")
}

#[cfg(feature = "retail-12-1-0")]
fn seed_scalar_map_secret_env() -> WowLuaEnv {
    use rilua::LuaApiMut;
    use rilua::table_security::wrap_host_secret_number;

    let env = seed_scalar_map_env();
    {
        let loader = env.loader_env();
        let mut lua = loader.rilua_mut();
        rilua::table_security::register_table_security(&mut lua)
            .expect("register authentic VM security helpers");
        let secret = wrap_host_secret_number(lua.state_mut(), 84.0);
        lua.state_mut().push(secret);
        let inserted = lua.set_global_val("ScalarMapSecret84", secret);
        lua.state_mut().pop();
        inserted.expect("root authentic host secret number in Lua");
    }
    env
}

#[cfg(feature = "retail-12-1-0")]
fn assert_untainted_secret_query(api: &str, result_assertion: &str) {
    let env = seed_scalar_map_secret_env();
    env.exec(&format!(
        r#"
        assert(issecure(), 'untainted caller')
        local parent_taint = debug.getstacktaint()
        local secret = ScalarMapSecret84
        assert(issecretvalue(secret), 'authentic host secret')
        local function capture(...)
            assert(select('#', ...) == 1, 'exactly one result')
            local value = ...
            {result_assertion}
        end
        capture(C_Map.{api}(secret))
        assert(rawequal(secret, ScalarMapSecret84), 'same rooted wrapper')
        assert(issecretvalue(secret), 'wrapper remains secret')
        assert(debug.getstacktaint() == parent_taint, 'caller taint preserved')
        assert(issecure(), 'caller remains secure')
        "#,
    ))
    .expect("untainted scalar query accepts authentic secret map 84");
}

#[cfg(feature = "retail-12-1-0")]
fn assert_tainted_scalar_query(api: &str, result_assertion: &str) {
    let env = seed_scalar_map_secret_env();
    env.exec(&format!(
        r#"
        assert(issecure(), 'secure parent')
        local parent_taint = debug.getstacktaint()
        local secret = ScalarMapSecret84
        assert(issecretvalue(secret), 'authentic host secret')
        local function addon()
            assert(debug.getstacktaint() == 'ScalarMapAddon', 'addon taint active')
            local function capture(...)
                assert(select('#', ...) == 1, 'ordinary ID returns exactly one result')
                local value = ...
                {result_assertion}
            end
            capture(C_Map.{api}(84))
            assert(debug.getstacktaint() == 'ScalarMapAddon', 'ordinary query preserves taint')
            local ok = pcall(C_Map.{api}, secret)
            assert(not ok, 'tainted secret query must reject')
            assert(debug.getstacktaint() == 'ScalarMapAddon', 'rejection preserves taint')
            assert(rawequal(secret, ScalarMapSecret84), 'same rooted wrapper in addon')
            assert(issecretvalue(secret), 'wrapper remains secret in addon')
        end
        debug.setobjecttaint(addon, 'ScalarMapAddon')
        assert(securecall(pcall, addon))
        assert(debug.getstacktaint() == parent_taint, 'parent taint restored')
        assert(issecure(), 'secure parent restored')
        assert(rawequal(secret, ScalarMapSecret84), 'same rooted wrapper in parent')
        assert(issecretvalue(secret), 'wrapper remains secret in parent')
        "#,
    ))
    .expect("tainted addon accepts ordinary selector but rejects authentic secret");
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_art_id_untainted_secret_returns_one_fixture_number() {
    assert_untainted_secret_query("GetMapArtID", ART_RESULT);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_info_untainted_secret_returns_one_fixture_details_table() {
    assert_untainted_secret_query("GetMapInfo", INFO_RESULT);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_art_id_tainted_addon_accepts_ordinary_and_rejects_secret() {
    assert_tainted_scalar_query("GetMapArtID", ART_RESULT);
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn get_map_info_tainted_addon_accepts_ordinary_and_rejects_secret() {
    assert_tainted_scalar_query("GetMapInfo", INFO_RESULT);
}

fn assert_ordinary_selector_rejections(env: &WowLuaEnv, api: &str) {
    env.exec(&format!(
        r#"
        local query = C_Map.{api}
        local function rejects(diagnostic, ...)
            local ok, err = pcall(query, ...)
            assert(not ok, 'invalid ordinary selector must reject')
            assert(type(err) == 'string', 'string diagnostic')
            assert(string.find(err, diagnostic, 1, true), err)
        end
        rejects('expected integer, got non-integer number at argument 1', 84.5)
        rejects('expected number, got string at argument 1', '84')
        rejects('expected number, got nil at argument 1')
        rejects('expected number, got boolean at argument 1', true)
        rejects('expected number, got table at argument 1', {{}})
        rejects('expected i32, value 2147483648 out of range at argument 1', 2147483648)
        rejects('expected i32, value -2147483649 out of range at argument 1', -2147483649)
        "#,
    ))
    .expect("ordinary scalar selector parsing and diagnostics remain unchanged");
}

#[test]
fn get_map_art_id_ordinary_fixture_absence_and_selector_compatibility() {
    let env = seed_scalar_map_env();
    if cfg!(client_map_tables) {
        env.exec(&format!(
            r#"
            for _,row in ipairs({{{{1453,{STORMWIND_ART}}},{{1436,{WESTFALL_ART}}}}}) do
                assert(select('#', C_Map.GetMapArtID(row[1]))==1)
                local value=C_Map.GetMapArtID(row[1]); assert(type(value)=='number' and value==row[2])
            end
            assert(select('#',C_Map.GetMapArtID(9999))==0)
            assert(select('#',C_Map.GetMapArtID(999999))==0)
        "#
        ))
        .unwrap();
        assert_ordinary_selector_rejections(&env, "GetMapArtID");
        return;
    }
    env.exec(&format!(
        r#"
        local function capture(...)
            assert(select('#', ...) == 1, 'exactly one ordinary result')
            local value = ...
            {ART_RESULT}
        end
        capture(C_Map.GetMapArtID(84))
        assert(select('#', C_Map.GetMapArtID(9999)) == 0, 'absent art returns zero values')
        assert(select('#', C_Map.GetMapArtID(999999)) == 0, 'outside ID returns zero values')
        "#,
    ))
    .expect("ordinary art lookup preserves fixture and absent-map return shape");
    assert_ordinary_selector_rejections(&env, "GetMapArtID");
}

/// The integer reader takes numeric text and cuts off a fraction (clean-room answer 492).
fn assert_info_selector_conversions(env: &WowLuaEnv, map: i32) {
    env.exec(&format!(
        r#"
        for _, selector in ipairs({{ {map}.5, '{map}', '{map}.9', ' +{map} ' }}) do
            assert(C_Map.GetMapInfo(selector).mapID == {map}, selector)
        end
        for _, selector in ipairs({{ true, 'abc', {{}}, 2147483648, -2147483649 }}) do
            local ok, message = pcall(C_Map.GetMapInfo, selector)
            assert(not ok and message:find('outside of expected range', 1, true), message)
        end
        "#,
    ))
    .expect("GetMapInfo converts its argument as the client does");
}

#[test]
fn get_map_info_ordinary_fixture_absence_and_selector_compatibility() {
    let env = seed_scalar_map_env();
    if cfg!(client_map_tables) {
        env.exec(r#"
            for _,row in ipairs({{1453,'Stormwind City'},{1436,'Westfall'}}) do
                assert(select('#',C_Map.GetMapInfo(row[1]))==1)
                local value=C_Map.GetMapInfo(row[1]); assert(type(value)=='table' and value.mapID==row[1] and value.name==row[2])
            end
            assert(select('#',C_Map.GetMapInfo(9999))==0)
            assert(select('#',C_Map.GetMapInfo(999999))==0)
        "#).unwrap();
        assert_info_selector_conversions(&env, 1453);
        return;
    }
    env.exec(&format!(
        r#"
        local function capture(...)
            assert(select('#', ...) == 1, 'exactly one ordinary result')
            local value = ...
            {INFO_RESULT}
        end
        capture(C_Map.GetMapInfo(84))
        assert(select('#', C_Map.GetMapInfo(9999)) == 0, 'unknown ID returns zero values')
        assert(select('#', C_Map.GetMapInfo(999999)) == 0, 'outside ID returns zero values')
        "#,
    ))
    .expect("ordinary info lookup preserves fixture and absent-map return shape");
    assert_info_selector_conversions(&env, 84);
}
