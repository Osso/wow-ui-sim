#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_chat_frame_base_top_level_frames_are_defined(env: &WowLuaEnv) {
    crate::common::assert_ui_globals(env,
        &["GeneralDockManager", "FloatingChatFrameManager", "ChatFrame1", "DEFAULT_CHAT_FRAME"],
        &[
            "ChatFrameMixin",
            "ChatAlertFrameMixin",
            "ChannelFrameButtonMixin",
            "MessageFrameScrollButtonMixin",
            "ChatFrameEditBoxBaseMixin",
            "ChatFrameEditBoxMixin",
            "FloatingChatFrameMixin",
            "PrimaryChatFrameMixin",
            "ChatFrameMenuButtonMixin",
            "SlashCmdList",
            "ChatTypeInfo",
        ],
    );
}
}

prefork_full_ui_case! {
fn chat_frame_add_message_runs_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("ChatFrame1:AddMessage('hello from blizzard_chat_frame_base test', 1, 1, 1)")
        .expect("ChatFrame1:AddMessage should run");

    let unexpected_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        unexpected_errors.is_empty(),
        "ChatFrame1:AddMessage emitted Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}
