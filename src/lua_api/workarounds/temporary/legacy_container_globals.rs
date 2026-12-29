//! Temporary legacy container/global locale wrappers.
//!
//! `C_Container` is the state-backed API surface. These globals exist for older
//! Blizzard/addon callers that still use pre-namespace names.

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_LOCALE_DEFAULT_LUA: &str = r#"
if GetLocale == nil then
    function GetLocale()
        return "enUS"
    end
end
"#;

const GAME_LOCALE_LUA: &str = r#"
if GAME_LOCALE == nil then
    GAME_LOCALE = GetLocale()
end
"#;

// Retail, PTR and Forever have this query only in `C_Container`.
#[cfg(not(modern_retail_api))]
const LEGACY_CONTAINER_GLOBALS_LUA: &str = r#"
if GetContainerItemInfo == nil and C_Container ~= nil then
    function GetContainerItemInfo(...)
        return C_Container.GetContainerItemInfo(...)
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(LEGACY_LOCALE_DEFAULT_LUA)?;
    lua.exec(GAME_LOCALE_LUA)?;
    #[cfg(not(modern_retail_api))]
    lua.exec(LEGACY_CONTAINER_GLOBALS_LUA)?;
    Ok(())
}

#[cfg(all(test, not(modern_retail_api)))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn keeps_game_locale_and_container_global_callable() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("legacy container globals should apply");
        }

        // The 12340 global returns the path of the texture first; the others return a table.
        let info_type = if cfg!(feature = "client-wrath") {
            "string"
        } else {
            "table"
        };
        env.exec(&format!("expectedItemInfoType = '{info_type}'"))
            .unwrap();

        let result: String = env
            .eval(
                r#"
                if GetLocale() ~= "enUS" then return "get_locale" end
                if GAME_LOCALE ~= GetLocale() then return "locale" end
                if ContainerFrameContainer ~= nil then return "vendor_owned_container" end
                if type(GetContainerItemInfo) ~= "function" then return "container_info" end
                local item_info = GetContainerItemInfo(0, 1)
                if type(item_info) ~= expectedItemInfoType then return "item_info" end
                return "ok"
                "#,
            )
            .expect("legacy container global probe should run");

        assert_eq!(result, "ok");
    }

    #[test]
    fn preserves_existing_legacy_container_globals() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            GAME_LOCALE = "custom"
            GetLocale = function() return "frFR" end
            GetContainerItemInfo = function() return "existing" end
            "#,
        )
        .expect("fixture should install existing legacy container globals");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("legacy container globals should apply");
        }

        let (game_locale, locale, item_info): (String, String, String) = env
            .eval("return GAME_LOCALE, GetLocale(), GetContainerItemInfo(0, 1)")
            .expect("legacy container preservation probe should run");

        assert_eq!(game_locale, "custom");
        assert_eq!(locale, "frFR");
        assert_eq!(item_info, "existing");
    }
}

#[cfg(all(test, feature = "client-retail"))]
mod retail_tests {
    use crate::lua_api::WowLuaEnv;
    #[test]
    fn retail_defers_container_owner_without_changing_other_legacy_globals() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            assert(ContainerFrameContainer == nil, 'original XML must own publication')
            assert(GetLocale() == 'enUS' and GAME_LOCALE == GetLocale())
            assert(GetContainerItemInfo == nil)
            assert(type(C_Container.GetContainerItemInfo(0, 1)) == 'table')
            originalOwner = { preserved = true }
            ContainerFrameContainer = originalOwner
        "#,
        )
        .unwrap();
        super::apply_bootstrap(&mut env.lua.borrow_mut()).unwrap();
        env.exec(r#"
            assert(ContainerFrameContainer == originalOwner)
            assert(originalOwner.ContainerFrames == nil, 'bootstrap must not synthesize parentArray')
        "#).unwrap();
    }
}
