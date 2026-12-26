//! Chat type defaults. The window state is `SimState.chat_windows`.

const CHAT_WINDOW_DEFAULTS_LUA: &str = r#"
ChatTypeInfo = ChatTypeInfo or {}
ChatTypeInfo.SYSTEM = ChatTypeInfo.SYSTEM or { r = 1, g = 1, b = 0, id = 1 }
ChatTypeInfo.BN_WHISPER = ChatTypeInfo.BN_WHISPER or {
  r = 0, g = 1, b = 0.96470594406128, id = 19,
}

ChatFrameUtil = ChatFrameUtil or {}
if ChatFrameUtil.GetChatWindowName == nil then
  function ChatFrameUtil.GetChatWindowName(index)
    return string.format("Chat Window %d", tonumber(index) or 1)
  end
end
"#;

const CHAT_FRAME_PLACEHOLDER_LUA: &str = r#"
if rawget(_G, "ChatFrame1") == nil and type(CreateFrame) == "function" then
  CreateFrame("ScrollingMessageFrame", "ChatFrame1", UIParent)
end
"#;

pub(crate) fn apply_bootstrap(
    lua: &mut rilua::Lua,
    skip_chat_frame_placeholder: bool,
) -> crate::Result<()> {
    lua.exec(CHAT_WINDOW_DEFAULTS_LUA)?;
    if !skip_chat_frame_placeholder {
        lua.exec(CHAT_FRAME_PLACEHOLDER_LUA)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_chat_type_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                if ChatTypeInfo.SYSTEM.id ~= 1 then return "system" end
                if ChatTypeInfo.BN_WHISPER.id ~= 19 then return "whisper" end
                if GetChatTypeIndex("SAY") ~= 2 or GetChatTypeIndex("GUILD") ~= 5 then return "index" end
                return "ok"
                "#,
            )
            .expect("chat defaults probe should run");
        assert_eq!(result, "ok");
    }
}
