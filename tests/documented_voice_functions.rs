//! Documented voice functions that the stock channel and accessibility code calls.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::c_api::c_voice_chat_channels::{VoiceChannel, VoiceMember};
use wow_ui_sim::lua_api::WowLuaEnv;

const RECORD_EVENTS: &str = r#"
    Seen = {}
    local frame = CreateFrame("Frame")
    for _, event in ipairs(...) do frame:RegisterEvent(event) end
    frame:SetScript("OnEvent", function(_, ...)
        local values = { ... }
        for index = 1, #values do values[index] = tostring(values[index]) end
        table.insert(Seen, table.concat(values, " "))
    end)
"#;

fn env_that_records(events: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create environment");
    let record = RECORD_EVENTS.replace("...) do frame", &format!("{{{events}}}) do frame"));
    env.exec(&record).expect("record events");
    env
}

fn seen(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(Seen, ', ')").expect("events")
}

#[test]
fn a_left_channel_is_deactivated_and_removed() {
    let env = env_that_records(
        "'VOICE_CHAT_CHANNEL_ACTIVATED', 'VOICE_CHAT_CHANNEL_DEACTIVATED', 'VOICE_CHAT_CHANNEL_REMOVED'",
    );
    env.state().borrow_mut().voice_chat.channels = vec![wow_ui_sim::lua_api::state::VoiceChannel {
        channel_id: 5,
        name: "Party".into(),
        channel_type: 2,
        members: Vec::new(),
    }];
    env.exec(
        r#"
        C_VoiceChat.ActivateChannel(5)
        C_VoiceChat.LeaveChannel(99)
        C_VoiceChat.LeaveChannel(5)
        assert(C_VoiceChat.GetActiveChannelID() == nil)
        assert(#C_VoiceChat.GetChannels() == 0)
        C_VoiceChat.LeaveChannel(5)
    "#,
    )
    .expect("leave the channel");
    assert_eq!(
        seen(&env),
        "VOICE_CHAT_CHANNEL_ACTIVATED 5, VOICE_CHAT_CHANNEL_DEACTIVATED 5, VOICE_CHAT_CHANNEL_REMOVED 5"
    );
}

#[test]
fn a_community_join_waits_for_the_service() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        local Communities = Enum.ChatChannelType.Communities
        assert(not C_VoiceChat.IsChannelJoinPending(Communities, "12", "3"))
        C_VoiceChat.RequestJoinAndActivateCommunityStreamChannel("12", "3")
        assert(C_VoiceChat.IsChannelJoinPending(Communities, "12", "3"))
        assert(not C_VoiceChat.IsChannelJoinPending(Communities, "12", "4"))
    "#,
    )
    .expect("pending join");
}

#[test]
fn transcription_changes_the_channel_once() {
    let env = env_that_records("'VOICE_CHAT_CHANNEL_TRANSCRIBING_CHANGED'");
    supply_active_channel(&env);
    env.exec(
        r#"
        C_VoiceChat.ActivateChannelTranscription(7)
        C_VoiceChat.ActivateChannelTranscription(7)
        assert(C_VoiceChat.GetChannelForChannelType(2).isTranscribing)
        C_VoiceChat.DeactivateChannelTranscription(7)
        C_VoiceChat.ActivateChannelTranscription(99)
    "#,
    )
    .expect("transcription");
    assert_eq!(
        seen(&env),
        "VOICE_CHAT_CHANNEL_TRANSCRIBING_CHANGED 7 true, VOICE_CHAT_CHANNEL_TRANSCRIBING_CHANGED 7 false"
    );
}

#[test]
fn the_player_is_found_in_the_active_channel_only() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec("assert(C_VoiceChat.GetLocalPlayerActiveChannelMemberInfo() == nil)")
        .expect("no channel");
    supply_active_channel(&env);
    env.exec("assert(C_VoiceChat.GetLocalPlayerActiveChannelMemberInfo().memberID == 3)")
        .expect("active channel");
    env.state().borrow_mut().voice_channels[0].is_active = false;
    env.exec("assert(C_VoiceChat.GetLocalPlayerActiveChannelMemberInfo() == nil)")
        .expect("inactive channel");
}

#[test]
fn supplied_push_to_talk_and_speak_for_me_send_their_events() {
    let env = env_that_records(
        "'VOICE_CHAT_PTT_BUTTON_PRESSED_STATE_CHANGED', 'VOICE_CHAT_SPEAK_FOR_ME_FEATURE_STATUS_UPDATED'",
    );
    env.exec(
        r#"
        assert(C_VoiceChat.GetPTTButtonPressedState() == nil)
        assert(C_VoiceChat.IsSpeakForMeAllowed() == false)
        A_Admin.SetPushToTalkPressed(true)
        A_Admin.SetSpeakForMeAllowed(true)
        A_Admin.SetSpeakForMeAllowed(true)
        assert(C_VoiceChat.GetPTTButtonPressedState() == true)
        assert(C_VoiceChat.IsSpeakForMeAllowed() == true)
    "#,
    )
    .expect("supplied voice input");
    assert_eq!(
        seen(&env),
        "VOICE_CHAT_PTT_BUTTON_PRESSED_STATE_CHANGED true, VOICE_CHAT_SPEAK_FOR_ME_FEATURE_STATUS_UPDATED"
    );
}

/// Channel 7 of type 2 with the player as member 3.
fn supply_active_channel(env: &WowLuaEnv) {
    let player = VoiceMember {
        guid: "Player-1-00000003".into(),
        name: "Alice".into(),
        is_local_player: true,
        volume: 50.0,
        is_muted_for_me: false,
        energy: 0.0,
        member_id: 3,
        is_active: true,
        is_speaking: false,
        is_muted_for_all: false,
        is_silenced: false,
    };
    env.state().borrow_mut().voice_channels = vec![VoiceChannel {
        name: "Party".into(),
        channel_id: 7,
        channel_type: 2,
        club_id: String::new(),
        stream_id: String::new(),
        volume: 1.0,
        is_active: true,
        is_muted: false,
        is_transmitting: false,
        is_transcribing: false,
        members: vec![player],
    }];
}
