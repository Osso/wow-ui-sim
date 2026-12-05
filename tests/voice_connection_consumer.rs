//! Retail AudioAssist registrant selects its voice-connection wait path.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
#[path = "fixtures/voice_members/model.rs"]
mod model;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn audio_assist_selects_connection_or_tts_wait_from_supplied_state(env: &WowLuaEnv) {
    env.exec(r#"
        local suffix = 'Blizzard_SettingsDefinitions_Shared/AudioAssist.lua'
        for _, callback in ipairs(SettingsRegistrar.registrants) do
            local info = debug.getinfo(callback, 'S')
            local path = info.source:gsub('\\', '/')
            if path:sub(-#suffix) == suffix then
                assert(not AudioAssistOriginal)
                AudioAssistOriginal = callback
            end
        end
        assert(AudioAssistOriginal, 'runtime-selected AudioAssist registrant missing')
        local oldVertical = Settings.RegisterVerticalLayoutCategory
        local oldRegister = Settings.RegisterCategory
        local oldOnce = EventUtil.RegisterOnceFrameEventAndCallback
        local oldVoices = C_VoiceChat.GetRemoteTtsVoices
        function ObserveAudioAssist()
            local observed
            Settings.RegisterVerticalLayoutCategory = function() return {}, {} end
            Settings.RegisterCategory = function() end
            EventUtil.RegisterOnceFrameEventAndCallback = function(event) observed = event end
            C_VoiceChat.GetRemoteTtsVoices = function() return {} end
            local ok, err = pcall(AudioAssistOriginal)
            Settings.RegisterVerticalLayoutCategory = oldVertical
            Settings.RegisterCategory = oldRegister
            EventUtil.RegisterOnceFrameEventAndCallback = oldOnce
            C_VoiceChat.GetRemoteTtsVoices = oldVoices
            assert(ok, tostring(err))
            return observed
        end
        assert(ObserveAudioAssist() == 'VOICE_CHAT_CONNECTION_SUCCESS')
    "#).unwrap();
    env.state().borrow_mut().voice_chat.connection_ready = true;
    env.exec("assert(ObserveAudioAssist() == 'VOICE_CHAT_TTS_VOICES_UPDATE')").unwrap();
    env.state().borrow_mut().voice_chat.connection_ready = false;
    env.exec("assert(ObserveAudioAssist() == 'VOICE_CHAT_CONNECTION_SUCCESS')").unwrap();
}
}

prefork_full_ui_case! {
fn original_communities_voice_roster_and_local_member(env: &WowLuaEnv) {
    model::supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/roster.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_voice_activity_identity_and_chat_notifications(env: &WowLuaEnv) {
    model::supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/activity.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_voice_mute_buttons_and_volume_slider(env: &WowLuaEnv) {
    model::supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/controls.lua")).unwrap();
}
}

// Preserve the historical standalone channel snapshot test in a registered group.
prefork_full_ui_case! {
fn voice_channel_supplied_snapshot_preserves_original_contract(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/voice_members/snapshot-before.lua")).unwrap();
    model::supply_raid_voice(env);
    env.exec(include_str!("fixtures/voice_members/snapshot-after.lua")).unwrap();
}
}
