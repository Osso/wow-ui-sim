#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_chat_frame_top_level_frames_are_defined(env: &WowLuaEnv) {
    crate::common::assert_ui_globals(env,
        &["ChatConfigFrame", "ChatAlertFrame", "TextToSpeechFrame", "BattlegroundChatFilters"],
        &[
            "VoiceChatHeadsetButtonMixin",
            "VoiceChatHeadsetMixin",
            "VoiceChatTranscriptionButtonMixin",
            "VoiceChatTranscriptionMixin",
            "VoiceChatDotsMixin",
            "SpeechToTextMixin",
            "TextToSpeechButtonMixin",
            "TTSSettingsSliderMixin",
            "BattlegroundChatFiltersMixin",
            "ChatWindowTabMixin",
            "ChatConfigFrameTabManagerMixin",
            "ChatConfigWideCheckboxManagerMixin",
            "ChatConfigWideCheckboxMixin",
            "TextToSpeechCharacterSpecificButtonMixin",
        ],
    );
}
}

prefork_full_ui_case! {
fn chat_config_frame_show_and_hide_run_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("ChatConfigFrame:Show(); ChatConfigFrame:Hide()")
        .expect("ChatConfigFrame Show/Hide should run");

    let unexpected_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        unexpected_errors.is_empty(),
        "ChatConfigFrame Show/Hide emitted Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}
