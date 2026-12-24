//! `C_GameRules` missing-member diagnostics and temporary cast-bar default.
//!
//! Game rule queries are Rust-backed by `SimState::game_rules`.
//! Unmodeled members remain nil.

const GAME_RULES_NAMESPACE_LUA: &str = r#"
if type(C_GameRules) ~= "table" then
    C_GameRules = {}
end

GameRulesUtil = GameRulesUtil or {}
"#;

const GAME_RULES_NAMESPACE_DIAGNOSTIC_LUA: &str = r#"
local function GameRulesNamespaceFallback(t, key)
    if type(__wow_record_nil_symbol_access) == "function" then
        __wow_record_nil_symbol_access("C_GameRules", key, nil, nil)
    end
    return nil
end

local mt = getmetatable(C_GameRules)
if mt == nil then
    setmetatable(C_GameRules, { __index = GameRulesNamespaceFallback })
elseif mt.__index == nil then
    mt.__index = GameRulesNamespaceFallback
end
"#;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const CAST_BAR_VISIBILITY_DEFAULT_LUA: &str = r#"
if rawget(GameRulesUtil, "ShouldShowPlayerCastBar") == nil then
    function GameRulesUtil.ShouldShowPlayerCastBar()
        return true
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(GAME_RULES_NAMESPACE_LUA)?;
    // Modern Retail-family profiles expose plain C_* tables without a
    // diagnostic metatable; classic profiles keep missing-member logging.
    if !crate::client_profile::ACTIVE.uses_wowless_pass_geometry() {
        lua.exec(GAME_RULES_NAMESPACE_DIAGNOSTIC_LUA)?;
    }
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(CAST_BAR_VISIBILITY_DEFAULT_LUA)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        lua.exec(
            r#"
            -- User-approved simulator default, not evidence of native behavior.
            -- Missing system: account-wide keybinding policy.
            function C_GameRules.IsAccountKeyBindingsEnabled()
                return false
            end
        "#,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn preserves_rust_backed_methods_and_leaves_unmodeled_members_nil() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec("A_Admin.SetGameRule('CharacterlessLogin', true)")
            .expect("admin game rule should set");

        let result: String = env
            .eval(
                r#"
                if not C_GameRules.IsGameRuleActive(Enum.GameRule.CharacterlessLogin) then
                    return "lost_rust_method"
                end
                if C_GameRules.NotAModeledRealmRule ~= nil then
                    return "fabricated_member"
                end
                if type(GameRulesUtil) ~= "table" then
                    return "missing_util"
                end
                return "ok"
                "#,
            )
            .expect("game rules fallback probe should run");

        assert_eq!(result, "ok");

        #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
        assert_eq!(
            env.eval::<bool>("return GameRulesUtil.ShouldShowPlayerCastBar()")
                .expect("retained cast-bar default should run"),
            true
        );
    }
}
