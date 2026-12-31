//! Temporary inventory query defaults not backed by equipment state yet.
//!
//! `GetInventoryItemID` and related equipped-item probes are SimState-backed in
//! `globals::inventory_probes`. Keep only still-unmodeled inventory lookup
//! fallbacks here instead of in generic global stub tables.

#[cfg(not(feature = "retail-12-0-0"))]
const LEGACY_RELIC_QUERY_LUA: &str = r#"
if IsArtifactRelicItem == nil then
    function IsArtifactRelicItem()
        return false
    end
end
"#;

// Retail and Forever publish the supplied item classification from Rust.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const INVENTORY_QUERY_DEFAULTS_LUA: &str = r#"
if IsInventoryItemProfessionBag == nil then
    function IsInventoryItemProfessionBag(_unit, _slot)
        return false
    end
end

"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(feature = "retail-12-0-0"))]
    lua.exec(LEGACY_RELIC_QUERY_LUA)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(INVENTORY_QUERY_DEFAULTS_LUA)?;
    let _ = lua;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_unmodeled_profession_bag_default() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: (String, i64) = env
            .eval(
                r##"
                return type(IsInventoryItemProfessionBag),
                       select("#", IsInventoryItemProfessionBag("player", 20))
                "##,
            )
            .expect("profession bag fallback probe should run");

        let expected_returns = if crate::client_profile::ACTIVE.shares_retail_12_api() {
            0
        } else {
            1
        };
        assert_eq!(result, ("function".to_string(), expected_returns));
    }

    #[test]
    fn preserves_existing_profession_bag_function() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec("function IsInventoryItemProfessionBag() return true end")
            .expect("fixture should install existing profession bag probe");

        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("inventory query defaults should apply");
        }

        let value: bool = env
            .eval(r#"return IsInventoryItemProfessionBag("player", 20)"#)
            .expect("profession bag preservation probe should run");

        assert!(value);
    }
}
