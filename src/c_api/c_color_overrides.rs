#[cfg(all(
    any(modern_retail_api, feature = "client-mists"),
    modern_retail_api,
    test
))]
use crate::lua_api::methods::table_set_static;
#[cfg(any(
    all(
        any(modern_retail_api, feature = "client-mists"),
        feature = "client-retail",
        not(modern_retail_api),
        test
    ),
    all(
        any(modern_retail_api, feature = "client-mists"),
        feature = "retail-12-1-5",
        not(modern_retail_api),
        test
    )
))]
use rilua::LuaApiMut;
#[cfg(any(
    all(
        any(modern_retail_api, feature = "client-mists"),
        feature = "client-retail",
        test
    ),
    all(
        any(modern_retail_api, feature = "client-mists"),
        modern_retail_api,
        test
    )
))]
use rilua::Val;
#[cfg(all(
    any(modern_retail_api, feature = "client-mists"),
    modern_retail_api,
    test
))]
use sim_base::c_api::c_color_overrides::read_override_record;
#[cfg(all(
    any(modern_retail_api, feature = "client-mists"),
    feature = "retail-12-1-5",
    test
))]
use sim_system::c_api::c_color_overrides::PLAYER_COLOR_OVERRIDES_CVAR;
pub use sim_system::c_api::c_color_overrides::load_color_overrides;
pub(crate) use sim_system::c_api::c_color_overrides::register;
pub use sim_system::c_api::c_color_overrides::save_color_overrides;
#[cfg(all(
    any(modern_retail_api, feature = "client-mists"),
    modern_retail_api,
    test
))]
use sim_system::c_api::c_color_overrides::store_override_record;

#[cfg(all(test, any(modern_retail_api, feature = "client-mists")))]
mod tests {
    #[cfg(modern_retail_api)]
    use super::*;
    #[cfg(any(
        feature = "client-mists",
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "retail-12-1-5",
        modern_retail_api
    ))]
    use crate::lua_api::WowLuaEnv;
    #[cfg(feature = "client-retail")]
    use crate::lua_api::methods::{registry_get, table_get_static};
    #[cfg(modern_retail_api)]
    use rilua::LuaApiMut;

    #[cfg(feature = "client-retail")]
    const SECURE_COLOR_OVERRIDE_HANDLERS_PROBE: &str = r#"
                ColorMixin = {}
                local ordinary = rawget(_G, "C_ColorOverrides")
                local secure = rawget(__secureenv, "C_ColorOverrides")
                local names = {
                    "ClearColorOverrides",
                    "GetColorForQuality",
                    "GetColorOverrideInfo",
                    "GetDefaultColorForQuality",
                    "RemoveColorOverride",
                    "SetColorOverride",
                }
                for _, name in ipairs(names) do
                    local publicHandler = rawget(ordinary, name)
                    local secureHandler = rawget(secure, name)
                    if type(publicHandler) ~= "function" or type(secureHandler) ~= "function" then
                        return name .. ":missing"
                    end
                    if rawequal(publicHandler, secureHandler) then
                        return name .. ":shared"
                    end
                end

                local color = { r = 0.2, g = 0.4, b = 0.6, a = 0.8 }
                secure.SetColorOverride(0, color)
                local secureInfo = secure.GetColorOverrideInfo(0)
                local publicInfo = ordinary.GetColorOverrideInfo(0)
                if secureInfo == nil or publicInfo == nil then return "set_not_visible" end
                if secureInfo.overrideType ~= 0 or publicInfo.overrideType ~= 0 then
                    return "wrong_override_type"
                end

                local secureColor = secure.GetColorForQuality(0)
                local publicColor = ordinary.GetColorForQuality(0)
                if secureColor.r ~= publicColor.r then return "quality_color_mismatch" end
                if secureColor.g ~= publicColor.g then return "quality_color_mismatch" end
                if secureColor.b ~= publicColor.b then return "quality_color_mismatch" end
                if secureColor.a ~= publicColor.a then return "quality_color_mismatch" end
                local secureDefault = secure.GetDefaultColorForQuality(0)
                local publicDefault = ordinary.GetDefaultColorForQuality(0)
                if secureDefault.r ~= publicDefault.r then return "default_color_mismatch" end
                if secureDefault.g ~= publicDefault.g then return "default_color_mismatch" end
                if secureDefault.b ~= publicDefault.b then return "default_color_mismatch" end
                if secureDefault.a ~= publicDefault.a then return "default_color_mismatch" end

                secure.RemoveColorOverride(0)
                if ordinary.GetColorOverrideInfo(0) ~= nil then return "secure_remove_not_visible" end
                ordinary.SetColorOverride(0, color)
                ordinary.RemoveColorOverride(0)
                if secure.GetColorOverrideInfo(0) ~= nil then return "ordinary_remove_not_visible" end
                ordinary.SetColorOverride(0, color)
                secure.ClearColorOverrides()
                if secure.GetColorOverrideInfo(0) ~= nil then return "secure_clear_not_visible" end
                secure.SetColorOverride(0, color)
                ordinary.ClearColorOverrides()
                if secure.GetColorOverrideInfo(0) ~= nil then return "ordinary_clear_not_visible" end
                return "ok"
                "#;

    #[cfg(feature = "retail-12-1-5")]
    const INITIAL_OVERRIDES_LUA: &str = r#"
        ColorMixin = {}
        C_ColorOverrides.SetColorOverride(0, { r = 0.2, g = 0.4, b = 0.6, a = 0.8 })
        C_ColorOverrides.SetColorOverride(5, { r = 0.1, g = 0.3, b = 0.5, a = 0.7 })
    "#;
    #[cfg(feature = "retail-12-1-5")]
    const MUTATE_BEFORE_LOAD_LUA: &str = r#"
        ColorMixin = {}
        C_ColorOverrides.SetColorOverride(0, { r = 1, g = 1, b = 1, a = 1 })
        C_ColorOverrides.SetColorOverride(2, { r = 1, g = 0, b = 0, a = 1 })
    "#;
    #[cfg(feature = "retail-12-1-5")]
    const ASSERT_RESTORED_OVERRIDES_LUA: &str = r#"
        local poor = C_ColorOverrides.GetColorForQuality(0)
        local legendary = C_ColorOverrides.GetColorForQuality(5)
        local stale = C_ColorOverrides.GetColorOverrideInfo(2)
        if math.abs(poor.r - 51 / 255) > 0.000001 then return "poor_r" end
        if math.abs(poor.a - 204 / 255) > 0.000001 then return "poor_a" end
        if math.abs(legendary.g - 77 / 255) > 0.000001 then return "legendary_g" end
        if math.abs(legendary.a - 179 / 255) > 0.000001 then return "legendary_a" end
        if stale ~= nil then return "stale_type" end
        return "ok"
    "#;

    #[cfg(modern_retail_api)]
    #[test]
    fn item_quality_provider_preserves_null_and_empty_text_70688_70707() {
        let env = WowLuaEnv::new().unwrap();
        for text in [None, Some("")] {
            {
                let mut lua = env.rilua_mut();
                let state = lua.state_mut();
                store_override_record(state, 7, 0xff00ff00);
                let record = read_override_record(state, 7);
                let value = text.map_or(Val::Nil, |s| {
                    crate::lua_api::methods::create_string(state, s)
                });
                table_set_static(state, record, "colorString", value);
            }
            let values: (f64, f64, f64, Option<String>) =
                env.eval("return C_Item.GetItemQualityColor(8)").unwrap();
            assert_eq!(values, (0.0, 1.0, 0.0, text.map(str::to_owned)));
        }
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn secure_color_override_namespace_matches_verified_r88y_members() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        let members = secure_color_override_member_names(&env);
        assert_eq!(
            members,
            vec![
                "ClearColorOverrides".to_owned(),
                "GetColorForQuality".to_owned(),
                "GetColorOverrideInfo".to_owned(),
                "GetDefaultColorForQuality".to_owned(),
                "RemoveColorOverride".to_owned(),
                "SetColorOverride".to_owned(),
            ]
        );
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn secure_color_override_handlers_are_distinct_and_share_state() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        let result: String = env
            .eval(SECURE_COLOR_OVERRIDE_HANDLERS_PROBE)
            .expect("secure and ordinary C_ColorOverrides handlers should run");
        assert_eq!(result, "ok");
    }

    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn player_color_overrides_setting_roundtrips_and_replaces_active_records() {
        assert_eq!(roundtrip_player_color_overrides_setting(), "ok");
    }

    #[cfg(feature = "retail-12-1-5")]
    fn roundtrip_player_color_overrides_setting() -> String {
        let session = tempfile::tempdir().expect("CVar session directory should create");
        let session_path = session.path().to_path_buf();
        let env = WowLuaEnv::with_session_wtf_path(session_path.clone())
            .expect("Lua environment should initialize");
        env.exec(INITIAL_OVERRIDES_LUA)
            .expect("initial records should set");
        save_player_color_overrides(&env);
        assert_setting_contains_overrides(&env);

        let restored = WowLuaEnv::with_session_wtf_path(session_path)
            .expect("restored Lua environment should initialize");
        restored
            .exec(MUTATE_BEFORE_LOAD_LUA)
            .expect("extra records should set");
        load_player_color_overrides(&restored);
        restored
            .eval(ASSERT_RESTORED_OVERRIDES_LUA)
            .expect("loaded records should be queryable")
    }

    #[cfg(feature = "retail-12-1-5")]
    fn save_player_color_overrides(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        save_color_overrides(lua.state_mut()).expect("setting save should succeed");
    }

    #[cfg(feature = "retail-12-1-5")]
    fn load_player_color_overrides(env: &WowLuaEnv) {
        let mut lua = env.rilua_mut();
        load_color_overrides(lua.state_mut()).expect("setting load should succeed");
    }

    #[cfg(feature = "retail-12-1-5")]
    fn assert_setting_contains_overrides(env: &WowLuaEnv) {
        let saved = env
            .state()
            .borrow()
            .cvars
            .get(PLAYER_COLOR_OVERRIDES_CVAR)
            .expect("save should write playerColorOverrides");
        assert!(!saved.is_empty());
    }

    #[cfg(feature = "client-retail")]
    fn secure_color_override_member_names(env: &WowLuaEnv) -> Vec<String> {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let secureenv = registry_get(state, "__secureenv");
        let namespace = table_get_static(state, secureenv, "C_ColorOverrides");
        let Val::Table(namespace) = namespace else {
            return Vec::new();
        };
        let table = state.gc.tables.get(namespace).expect("namespace table");
        let mut key = Val::Nil;
        let mut members = Vec::new();
        while let Some((next_key, _)) = table.next(key, &state.gc.string_arena).expect("next") {
            if let Val::Str(string) = next_key {
                if let Some(text) = state.gc.string_arena.get(string) {
                    members.push(String::from_utf8_lossy(text.data()).into_owned());
                }
            }
            key = next_key;
        }
        members.sort();
        members
    }

    /// The stock `ColorManager.lua` also runs in the secure environment.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_secure_environment_shares_the_color_overrides() {
        WowLuaEnv::new()
            .unwrap()
            .exec(
                r#"
            ColorMixin = {}
            local secure = rawget(__secureenv, "C_ColorOverrides")
            secure.SetColorOverride(0, { r = 1, g = 0, b = 0, a = 1 })
            assert(C_ColorOverrides.GetColorOverrideInfo(0).overrideType == 0)
            C_ColorOverrides.ClearColorOverrides()
            assert(secure.GetColorOverrideInfo(0) == nil)
        "#,
            )
            .unwrap();
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_quality_defaults_come_from_forever_catalog() {
        WowLuaEnv::new()
            .unwrap()
            .exec(
                r#"
            ColorMixin = { GetRGB = function(self) return self.r, self.g, self.b end }
            local function close(actual, expected)
                assert(math.abs(actual - expected) < 0.000001)
            end
            local poor = C_ColorOverrides.GetDefaultColorForQuality(0)
            -- Forever TSV ITEM_POOR_COLOR 0xff9d9d9d (157/255).
            close(poor.r, 157 / 255); close(poor.g, 157 / 255); close(poor.b, 157 / 255)
            local epic = C_ColorOverrides.GetDefaultColorForQuality(4)
            close(epic.r, 0.639216); close(epic.g, 0.207843); close(epic.b, 0.933333)
            local via_quality = C_ColorOverrides.GetColorForQuality(4)
            close(via_quality.r, epic.r); close(via_quality.g, epic.g); close(via_quality.b, epic.b)
        "#,
            )
            .unwrap();
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_color_overrides_namespace_absent() {
        let env = WowLuaEnv::new().unwrap();
        let absent: bool = env
            .eval("return rawget(_G, \"C_ColorOverrides\") == nil")
            .expect("mists namespace probe");
        assert!(absent, "C_ColorOverrides must stay absent on Mists");
    }
}
