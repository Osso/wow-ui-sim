//! Temporary `C_TradeInfo` warning default.
//!
//! The trade offer risk is not modeled on the Classic clients. Keep the inert
//! default explicit here until that state exists.

const TRADE_INFO_DEFAULTS_LUA: &str = r#"
C_TradeInfo = C_TradeInfo or __wow_namespace()

local function installTradeInfoDefault(name, fn)
    if rawget(C_TradeInfo, name) == nil then
        C_TradeInfo[name] = fn
    end
end

installTradeInfoDefault("ShouldShowTradeOfferWarning", function()
    return false
end)
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(TRADE_INFO_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    use crate::lua_api::WowLuaEnv;

    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    #[test]
    fn installs_trade_info_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let should_warn: bool = env
            .eval("return C_TradeInfo.ShouldShowTradeOfferWarning()")
            .expect("trade info default should be callable");

        assert!(!should_warn);
    }

    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    #[test]
    fn preserves_existing_trade_info_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_TradeInfo = C_TradeInfo or __wow_namespace()

            function C_TradeInfo.ShouldShowTradeOfferWarning()
                return true
            end
            function C_TradeInfo.PickupTradeMoney(_amount)
                return "picked"
            end
            "#,
        )
        .expect("fixture should install existing C_TradeInfo providers");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: (bool, String) = env
            .eval(
                r#"
                return C_TradeInfo.ShouldShowTradeOfferWarning(),
                    C_TradeInfo.PickupTradeMoney(1000)
                "#,
            )
            .expect("existing C_TradeInfo providers should remain callable");

        assert_eq!(result, (true, "picked".to_string()));
    }
}
