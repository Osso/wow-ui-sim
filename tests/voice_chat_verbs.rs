//! Integration tests for `src/lua_api/globals/voice_chat_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-ptr"))]
use crate::common::event_log;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[cfg(not(modern_retail_api))]
/// Run one call and the following timer pass; return every delivered event.
fn delivered(env: &WowLuaEnv, code: &str) -> Vec<String> {
    event_log::install(env);
    env.exec(code).unwrap();
    env.process_timers().unwrap();
    event_log::take(env)
}

// ── Defaults ──────────────────────────────────────────────────────────────────

#[test]
fn voice_chat_defaults_are_full_volume_unmuted_no_headset() {
    let env = env();
    let st = env.state().borrow();
    assert!((st.voice_chat.microphone_volume - 1.0).abs() < 1e-6);
    assert!((st.voice_chat.output_volume - 1.0).abs() < 1e-6);
    assert!(!st.voice_chat.muted);
    assert!(!st.voice_chat.deafened);
    assert!(!st.voice_chat.headset_mode);
}

// ── GetMicrophoneVolume ───────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn get_microphone_volume_reads_current_value() {
    let env = env();
    env.state().borrow_mut().voice_chat.microphone_volume = 0.42;
    let v: f64 = env.eval("return VoiceChat_GetMicrophoneVolume()").unwrap();
    assert!((v - 0.42).abs() < 1e-5);
}

// ── SetMicrophoneVolume ───────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn set_microphone_volume_stores_and_sends_no_event() {
    // No client documents an event for this call.
    let env = env();
    assert!(delivered(&env, "VoiceChat_SetMicrophoneVolume(0.5)").is_empty());
    assert!((env.state().borrow().voice_chat.microphone_volume - 0.5).abs() < 1e-5);
}

#[test]
#[cfg(not(modern_retail_api))]
fn set_microphone_volume_clamps_out_of_range() {
    let env = env();
    env.exec(
        "VoiceChat_SetMicrophoneVolume(2.0)
               VoiceChat_SetMicrophoneVolume(-1.0)",
    )
    .unwrap();
    let v = env.state().borrow().voice_chat.microphone_volume;
    assert!((v - 0.0).abs() < 1e-6, "negative input must clamp to 0");
}

// ── SetOutputVolume ───────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn set_output_volume_stores_and_sends_no_event() {
    // No client documents an event for this call.
    let env = env();
    assert!(delivered(&env, "VoiceChat_SetOutputVolume(0.25)").is_empty());
    assert!((env.state().borrow().voice_chat.output_volume - 0.25).abs() < 1e-5);
}

// ── VoiceChatHeadsetModeCheck ─────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn headset_mode_check_flags_state_and_sends_no_event() {
    // No client documents an event for this call.
    let env = env();
    assert!(delivered(&env, "VoiceChatHeadsetModeCheck()").is_empty());
    assert!(env.state().borrow().voice_chat.headset_mode);
}

// ── C_VoiceChat settings ──────────────────────────────────────────────────────

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn voice_setting_changes_signal_once_at_the_call() {
    let env = env();
    env.exec("C_VoiceChat.SetCommunicationMode(0)").unwrap();
    event_log::install(&env);
    env.exec(
        r#"
        C_VoiceChat.SetMuted(true)
        C_VoiceChat.SetMuted(true)
        C_VoiceChat.ToggleDeafened()
        C_VoiceChat.SetCommunicationMode(1)
        "#,
    )
    .unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            "VOICE_CHAT_MUTED_CHANGED|true",
            "VOICE_CHAT_DEAFENED_CHANGED|true",
            "VOICE_CHAT_COMMUNICATION_MODE_CHANGED|1"
        ]
    );
}
