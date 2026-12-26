//! Temporary `C_ChatInfo` no-state defaults.
//!
//! Channel lookup and message sending are Rust-backed elsewhere. These
//! emote/caution/chat-line compatibility methods stay explicit here until the
//! simulator models the related chat state.

// Retail and Forever use Rust-owned chat restriction, emote and chat-link responses.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_CHAT_DEFAULTS_LUA: &str = r#"
C_ChatInfo = C_ChatInfo or __wow_namespace()
if rawget(C_ChatInfo, "CancelEmote") == nil then
    function C_ChatInfo.CancelEmote() end
end
if rawget(C_ChatInfo, "PerformEmote") == nil then
    function C_ChatInfo.PerformEmote(_emoteToken) return false end
end
if rawget(C_ChatInfo, "AreOutgoingAddonChatMessagesRestricted") == nil then
    function C_ChatInfo.AreOutgoingAddonChatMessagesRestricted() return false end
end
if rawget(C_ChatInfo, "UncensorChatLine") == nil then
    function C_ChatInfo.UncensorChatLine(_chatLine) end
end
if rawget(C_ChatInfo, "DropCautionaryChatMessage") == nil then
    function C_ChatInfo.DropCautionaryChatMessage(_messageID) end
end
if rawget(C_ChatInfo, "SendCautionaryChatMessage") == nil then
    function C_ChatInfo.SendCautionaryChatMessage(_messageID) end
end
"#;

#[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
const LEGACY_CHAT_LINE_DEFAULTS_LUA: &str = r#"
if rawget(C_ChatInfo, "IsTimerunningPlayer") == nil then
    function C_ChatInfo.IsTimerunningPlayer(_guid) return false end
end
if rawget(C_ChatInfo, "ReplaceIconAndGroupExpressions") == nil then
    C_ChatInfo.ReplaceIconAndGroupExpressions = function(text) return text end
end
"#;

pub(crate) fn apply_bootstrap(_lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    _lua.exec(LEGACY_CHAT_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    _lua.exec(LEGACY_CHAT_LINE_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_chat_info_no_state_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if C_ChatInfo.PerformEmote("wave") ~= false then return "perform" end
                if C_ChatInfo.IsValidChatLine(1) ~= false then return "valid" end
                if C_ChatInfo.ReplaceIconAndGroupExpressions("hello") ~= "hello" then return "replace" end
                if C_ChatInfo.AreOutgoingAddonChatMessagesRestricted() ~= false then return "restricted" end
                if C_ChatInfo.GetChannelRulesetForChannelID(1) ~= 0 then return "ruleset-id" end
                if C_ChatInfo.GetChannelRuleset("General") ~= 0 then return "ruleset" end
                if C_ChatInfo.GetChatLineText(1, 1) ~= nil then return "line-text" end
                if C_ChatInfo.IsTimerunningPlayer() ~= false then return "timerunning" end
                if C_ChatInfo.GetChannelShortcutForChannelID(1) ~= "" then return "shortcut-id" end
                C_ChatInfo.CancelEmote()
                C_ChatInfo.UncensorChatLine(1)
                C_ChatInfo.DropCautionaryChatMessage(1)
                C_ChatInfo.SendCautionaryChatMessage(1)
                return "ok"
                "#,
            )
            .expect("C_ChatInfo no-state defaults should be callable");

        assert_eq!(result, "ok");

        // The 3.3.5 client has no reserved chat windows.
        #[cfg(not(feature = "client-wrath"))]
        assert_eq!(
            env.eval::<i32>("return C_ChatInfo.GetNumReservedChatWindows()")
                .unwrap(),
            0
        );
    }

    #[test]
    fn preserves_existing_chat_info_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_ChatInfo = C_ChatInfo or __wow_namespace()

            function C_ChatInfo.PerformEmote(_emoteToken)
                return true
            end
            function C_ChatInfo.GetNumReservedChatWindows()
                return 3
            end
            function C_ChatInfo.ReplaceIconAndGroupExpressions(text)
                return "existing:" .. text
            end
            "#,
        )
        .expect("fixture should install existing C_ChatInfo providers");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: String = env
            .eval(
                r#"
                return tostring(C_ChatInfo.PerformEmote("wave")) .. ":" ..
                    C_ChatInfo.GetNumReservedChatWindows() .. ":" ..
                    C_ChatInfo.ReplaceIconAndGroupExpressions("hello")
                "#,
            )
            .expect("existing C_ChatInfo providers should remain callable");

        assert_eq!(result, "true:3:existing:hello");
    }
}
