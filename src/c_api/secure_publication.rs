use rilua::LuaResult;
use rilua::runtime_error;
use sim_loading::c_api::secure_publication::PTR_FLAG;
pub(crate) use sim_loading::c_api::secure_publication::publish_verified_secure_namespace_members;
pub(crate) use sim_loading::c_api::secure_publication::register_namespace_function_from_r88y;
pub(crate) use sim_loading::c_api::secure_publication::verified_r88y_flag;

pub(crate) fn register_global_function_from_r88y(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        return crate::lua_api::globals::security::register_native_function_with_flags(
            lua, name, function, PTR_FLAG,
        );
    }
    if !crate::client_profile::has_secure_publication_table() {
        return Err(runtime_error(
            "secure publication is available only for Retail 12.1.5 and Forever",
        ));
    }
    let flag = verified_r88y_flag("_G", name)
        .ok_or_else(|| runtime_error(format!("R88y has no VERIFIED flag for _G.{name}")))?;
    crate::lua_api::globals::security::register_native_function_with_flags(
        lua, name, function, flag,
    )
}

pub(crate) fn register_global_function_if_missing_from_r88y(
    lua: &mut rilua::Lua,
    name: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        return crate::lua_api::globals::security::register_native_function_if_missing_with_flags(
            lua, name, function, PTR_FLAG,
        );
    }
    if !crate::client_profile::has_secure_publication_table() {
        return Err(runtime_error(
            "secure publication is available only for Retail 12.1.5 and Forever",
        ));
    }
    let flag = verified_r88y_flag("_G", name)
        .ok_or_else(|| runtime_error(format!("R88y has no VERIFIED flag for _G.{name}")))?;
    crate::lua_api::globals::security::register_native_function_if_missing_with_flags(
        lua, name, function, flag,
    )
}

#[cfg(test)]
mod tests {
    use super::super::secure_publication_data::VERIFIED_MEMBERS;
    use super::{publish_verified_secure_namespace_members, verified_r88y_flag};
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;
    use rilua::LuaApiMut;

    const VERIFIED_MANIFEST_PROBE: &str = r#"
                local ping = rawget(_G, "C_Ping")
                local securePing = rawget(__secureenv, "C_Ping")
                local services = rawget(_G, "C_CharacterServices")
                local secureServices = rawget(__secureenv, "C_CharacterServices")
                local privateAuras = rawget(_G, "C_UnitAurasPrivate")
                local securePrivateAuras = rawget(__secureenv, "C_UnitAurasPrivate")
                local color = rawget(_G, "C_UIColor")
                local secureColor = rawget(__secureenv, "C_UIColor")
                local store = rawget(_G, "C_StoreSecure")
                local secureStore = rawget(__secureenv, "C_StoreSecure")
                local function hasPublishedFunction(ordinary, secure, member)
                    if type(ordinary) ~= "table" or type(secure) ~= "table" then
                        return false
                    end
                    return type(rawget(ordinary, member)) == "function"
                        and type(rawget(secure, member)) == "function"
                end
                local function hasDistinctHandlers(ordinary, secure, member)
                    if type(ordinary) ~= "table" or type(secure) ~= "table" then
                        return false
                    end
                    local ordinaryHandler = rawget(ordinary, member)
                    local secureHandler = rawget(secure, member)
                    if type(ordinaryHandler) ~= "function"
                        or type(secureHandler) ~= "function" then
                        return false
                    end
                    return not rawequal(ordinaryHandler, secureHandler)
                end
                return hasPublishedFunction(ping, securePing, "GetDefaultPingOptions"),
                    hasPublishedFunction(
                        services,
                        secureServices,
                        "HasRequiredBoostForClassTrial"
                    ),
                    hasDistinctHandlers(color, secureColor, "GetColors"),
                    hasDistinctHandlers(store, secureStore, "GetProductGroups"),
                    type(securePrivateAuras) == "table"
                        and type(rawget(securePrivateAuras, "GetPrivateAuraAnchors")) == "function",
                    privateAuras == nil,
                    type(securePrivateAuras) == "table"
                        and type(rawget(securePrivateAuras, "AnchorPrivateAura")) == "function",
                    rawget(__secureenv, "GetForbiddenObjectTable") ~= nil
                        and rawget(_G, "GetForbiddenObjectTable") == nil,
                    type(rawget(_G, "RegisterEventCallback")) == "function"
                        and type(rawget(__secureenv, "RegisterEventCallback")) == "function",
                    type(rawget(_G, "CreateFromMixins")) == "function"
                        and type(rawget(__secureenv, "CreateFromMixins")) == "function",
                    type(rawget(_G, "newproxy")) == "function"
                        and rawget(__secureenv, "newproxy") == nil
                "#;
    #[cfg(feature = "client-retail")]
    const SCREEN_SWITCH_INITIAL_PROBE: &str = r#"
                local ordinaryNamespace = rawget(_G, "C_CharacterCreation")
                local secureNamespace = rawget(__secureenv, "C_CharacterCreation")
                local ordinary = type(ordinaryNamespace) == "table"
                    and rawget(ordinaryNamespace, "GetTrialBoostStartingLevel")
                local secure = type(secureNamespace) == "table"
                    and rawget(secureNamespace, "GetTrialBoostStartingLevel")
                return type(ordinary) == "function", type(secure) == "function"
                "#;
    #[cfg(feature = "client-retail")]
    const SCREEN_SWITCH_GLUE_PROBE: &str = r#"
                local ordinaryNamespace = rawget(_G, "C_CharacterCreation")
                local secureNamespace = rawget(__secureenv, "C_CharacterCreation")
                local ordinary = type(ordinaryNamespace) == "table"
                    and rawget(ordinaryNamespace, "GetTrialBoostStartingLevel")
                local secure = type(secureNamespace) == "table"
                    and rawget(secureNamespace, "GetTrialBoostStartingLevel")
                local ordinaryLevel = type(ordinary) == "function" and ordinary()
                local secureLevel = type(secure) == "function" and secure()
                return type(ordinary) == "function",
                    type(secure) == "function",
                    not rawequal(ordinary, secure),
                    type(ordinaryLevel) == "number",
                    type(secureLevel) == "number",
                    ordinaryLevel == secureLevel
                "#;
    #[cfg(feature = "client-retail")]
    const SCREEN_SWITCH_REPLACED_PROBE: &str = r#"
                local ordinary = C_Ping.GetDefaultPingOptions
                local secure = __secureenv.C_Ping.GetDefaultPingOptions
                return type(ordinary) == "function",
                    type(secure) == "function",
                    ordinary(),
                    secure()
                "#;
    #[cfg(feature = "client-retail")]
    const SCREEN_SWITCH_FLAG1_PROBE: &str = r#"
                return type(rawget(_G, "newproxy")) == "function",
                    rawget(__secureenv, "newproxy") == nil
                "#;

    #[test]
    fn verified_manifest_routes_implemented_functions_and_leaves_gaps_absent() {
        let env = WowLuaEnv::new().expect("lua env");
        if !crate::client_profile::has_secure_publication_table() {
            return;
        }
        let unmodeled = publish_verified_secure_namespace_members(
            env.rilua_mut().state_mut(),
            ScreenKind::Game,
        )
        .expect("verified publication is idempotent");
        assert_manifest_route_count(unmodeled);
        assert_verified_manifest_destinations(&env);
        assert_verified_r88y_flags();
    }

    fn assert_manifest_route_count(unmodeled: usize) {
        assert!(
            VERIFIED_MEMBERS.len() > unmodeled + 2,
            "at least two verified implementations should be routed"
        );
    }

    fn assert_verified_manifest_destinations(env: &WowLuaEnv) {
        let routes_and_gap: (
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
            bool,
        ) = env
            .eval(VERIFIED_MANIFEST_PROBE)
            .expect("verified R88y destinations should be observable");
        assert_eq!(
            routes_and_gap,
            (
                true, true, true, true, true, true, true, true, true, true, true
            )
        );
    }

    fn assert_verified_r88y_flags() {
        assert_eq!(
            verified_r88y_flag("C_Ping", "GetDefaultPingOptions"),
            Some(3)
        );
        assert_eq!(
            verified_r88y_flag("C_UnitAurasPrivate", "AnchorPrivateAura"),
            Some(2)
        );
        assert_eq!(verified_r88y_flag("_G", "GetForbiddenObjectTable"), Some(6));
        assert_eq!(
            verified_r88y_flag("C_CatalogShop", "GetAvailableCategoryIDs"),
            Some(3)
        );
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn screen_switch_publishes_late_flag3_and_keeps_flag1_ordinary_only() {
        let env = WowLuaEnv::new().expect("lua env");
        assert_pre_screen_flag3_absent(&env);
        assert_glue_screen_flag3_published(&env);
        replace_flag3_and_assert_late_handler(&env);
        assert_flag1_remains_ordinary_only(&env);
    }

    #[cfg(feature = "client-retail")]
    fn assert_pre_screen_flag3_absent(env: &WowLuaEnv) {
        let before: (bool, bool) = env
            .eval(SCREEN_SWITCH_INITIAL_PROBE)
            .expect("read pre-screen registration state");
        assert_eq!(before, (false, false));
    }

    #[cfg(feature = "client-retail")]
    fn assert_glue_screen_flag3_published(env: &WowLuaEnv) {
        env.set_screen_mode(ScreenKind::CharacterSelect);
        let late_flag3: (bool, bool, bool, bool, bool, bool) = env
            .eval(SCREEN_SWITCH_GLUE_PROBE)
            .expect("read late flag-3 publication");
        assert_eq!(late_flag3, (true, true, true, true, true, true));
    }

    #[cfg(feature = "client-retail")]
    fn replace_flag3_and_assert_late_handler(env: &WowLuaEnv) {
        env.exec("rawset(C_Ping, 'GetDefaultPingOptions', function() return 'late' end)")
            .expect("replace ordinary flag-3 namespace member");
        env.set_screen_mode(ScreenKind::Game);
        let replaced_flag3: (bool, bool, String, String) = env
            .eval(SCREEN_SWITCH_REPLACED_PROBE)
            .expect("read late flag-3 replacement behavior");
        assert_eq!(replaced_flag3, (true, true, "late".into(), "late".into()));
    }

    #[cfg(feature = "client-retail")]
    fn assert_flag1_remains_ordinary_only(env: &WowLuaEnv) {
        env.exec("rawset(_G, 'newproxy', function() return 'late' end)")
            .expect("replace ordinary flag-1 global for route test");
        env.set_screen_mode(ScreenKind::Game);
        let flag1: (bool, bool) = env
            .eval(SCREEN_SWITCH_FLAG1_PROBE)
            .expect("read late flag-1 publication");
        assert_eq!(flag1, (true, true));
    }

    #[cfg(feature = "client-retail")]
    fn secure_screen_members(env: &WowLuaEnv) -> (bool, bool) {
        env.eval(
            r#"
            local ping = rawget(__secureenv, "C_Ping")
            local creation = rawget(__secureenv, "C_CharacterCreation")
            return type(ping) == "table"
                    and type(rawget(ping, "GetDefaultPingOptions")) == "function",
                type(creation) == "table"
                    and type(rawget(creation, "GetTrialBoostStartingLevel")) == "function"
            "#,
        )
        .expect("secure Game and Glue member availability should be observable")
    }

    #[cfg(feature = "client-retail")]
    fn secure_store_presence(env: &WowLuaEnv) -> (bool, bool) {
        env.eval(
            r#"
            local store = rawget(__secureenv, "C_StoreSecure")
            return rawget(_G, "C_StoreSecure") == nil,
                type(store) == "table"
                    and type(rawget(store, "GetProductGroups")) == "function"
            "#,
        )
        .expect("public cleanup and secure Store membership should be observable")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn verified_flag3_secure_members_follow_game_and_glue_contexts() {
        let env = WowLuaEnv::new().expect("lua env");
        assert_eq!(secure_screen_members(&env), (true, false));

        env.set_screen_mode(ScreenKind::CharacterSelect);
        assert_eq!(secure_screen_members(&env), (false, true));

        env.set_screen_mode(ScreenKind::Game);
        assert_eq!(secure_screen_members(&env), (true, false));
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn public_store_cleanup_preserves_secure_registration_on_screen_change() {
        assert_eq!(
            verified_r88y_flag("C_StoreSecure", "GetProductGroups"),
            Some(3)
        );
        let env = WowLuaEnv::new().expect("lua env");
        assert_eq!(secure_store_presence(&env), (false, true));

        env.exec("C_StoreSecure = nil")
            .expect("ordinary Store namespace cleanup should succeed");
        assert_eq!(secure_store_presence(&env), (true, true));

        env.set_screen_mode(ScreenKind::Game);
        assert_eq!(secure_store_presence(&env), (true, true));
    }
}
