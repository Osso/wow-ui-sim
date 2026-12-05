//! Retail AudioAssist registrant selects its voice-connection wait path.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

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

fn voice_member(
    id: u32,
    guid: &str,
    name: &str,
    local: bool,
    active: bool,
    volume: f64,
) -> wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember {
    wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember {
        guid: guid.into(),
        name: name.into(),
        member_id: id,
        is_local_player: local,
        volume,
        is_muted_for_me: !active,
        energy: if active { 0.75 } else { 0.0 },
        is_active: active,
        is_speaking: active,
        is_muted_for_all: false,
        is_silenced: !active,
    }
}

fn voice_channel(
    id: u32,
    members: Vec<wow_ui_sim::c_api::c_voice_chat_channels::VoiceMember>,
) -> wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
    wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
        name: format!("Sample channel {id}"),
        channel_id: id,
        channel_type: id,
        club_id: String::new(),
        stream_id: String::new(),
        volume: 1.0,
        is_active: true,
        is_muted: false,
        is_transmitting: false,
        is_transcribing: false,
        members,
    }
}

fn supply_voice_members(env: &WowLuaEnv) {
    let alice = voice_member(7, "Player-1-00000007", "Alice", true, true, 35.0);
    let bob = voice_member(12, "Player-1-00000012", "Bob", false, false, 85.0);
    let eve = voice_member(19, "Player-1-00000019", "Eve", false, true, 35.0);
    let mut other_bob = bob.clone();
    other_bob.member_id = 39;
    let mut other_alice = alice.clone();
    other_alice.member_id = 23;
    let mut sim = env.state().borrow_mut();
    sim.voice_channels = vec![
        voice_channel(1, vec![alice, bob, eve]),
        voice_channel(2, vec![other_alice, other_bob]),
    ];
    sim.voice_chat.active_channel_id = Some(1);
}

prefork_full_ui_case! {
fn original_communities_voice_roster_and_local_member(env: &WowLuaEnv) {
    supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/roster.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_voice_activity_identity_and_chat_notifications(env: &WowLuaEnv) {
    supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/activity.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_voice_mute_buttons_and_volume_slider(env: &WowLuaEnv) {
    supply_voice_members(env);
    env.exec(include_str!("fixtures/voice_members/controls.lua")).unwrap();
}
}

// Preserve the historical standalone channel snapshot test in a registered group.
prefork_full_ui_case! {
fn voice_channel_supplied_snapshot_preserves_original_contract(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/voice_members/snapshot-before.lua")).unwrap();
    let mut raid = voice_channel(71, vec![voice_member(9, "Player-1-00000009", "Voice Player", false, true, 75.0)]);
    raid.members[0].energy = 0.25;
    raid.channel_type = 2;
    raid.name = "Raid Voice".into();
    raid.club_id = "9007199254740993".into();
    raid.stream_id = "20".into();
    raid.volume = 0.75;
    raid.is_transmitting = true;
    env.state().borrow_mut().voice_channels.push(raid);
    env.exec(include_str!("fixtures/voice_members/snapshot-after.lua")).unwrap();
}
}
