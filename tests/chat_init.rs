//! Integration tests for `src/lua_api/chat_init.rs`.
//!
//! These tests construct a bare WowLuaEnv (no full addon loading) and call the
//! chat_init helpers directly, asserting their observable side-effects via
//! `WowLuaEnv::eval`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── show_chat_frame ──────────────────────────────────────────────────────────

/// When ChatFrame1 is absent, show_chat_frame is a silent no-op.
#[test]
fn show_chat_frame_no_op_when_chat_frame1_absent() {
    let env = env();
    env.exec("ChatFrame1 = nil").unwrap();
    // Ensure ChatFrame1 is nil before calling the helper.
    let is_nil: bool = env.eval("return ChatFrame1 == nil").unwrap();
    assert!(is_nil, "test setup should clear ChatFrame1");
    // Must not panic or error.
    wow_ui_sim::lua_api::chat_init::show_chat_frame(&env);
}

/// When ChatFrame1 exists, show_chat_frame initialises _FakeChat with the four
/// channel tables. It sets DEFAULT_CHAT_FRAME on every client except Wrath,
/// where the vendor code sets it (FrameXML/ChatFrame.lua:6).
#[test]
fn show_chat_frame_sets_default_chat_frame_and_fake_chat() {
    let env = env();
    env.exec(r#"ChatFrame1 = CreateFrame("Frame", "ChatFrame1", UIParent)"#)
        .unwrap();

    let edit_box_is_absent: bool = env.eval("return ChatFrame1EditBox == nil").unwrap();
    assert!(edit_box_is_absent, "test requires no ChatFrame1EditBox");

    wow_ui_sim::lua_api::chat_init::show_chat_frame(&env);

    if !cfg!(feature = "client-wrath") {
        let same: bool = env.eval("return DEFAULT_CHAT_FRAME == ChatFrame1").unwrap();
        assert!(same, "DEFAULT_CHAT_FRAME should be ChatFrame1");
    }

    // _FakeChat must be populated with all four channels.
    let general_count: i64 = env.eval("return #_FakeChat.msgs.general").unwrap();
    assert!(general_count > 0, "general messages should be non-empty");

    let trade_count: i64 = env.eval("return #_FakeChat.msgs.trade").unwrap();
    assert!(trade_count > 0, "trade messages should be non-empty");

    let say_count: i64 = env.eval("return #_FakeChat.msgs.say").unwrap();
    assert!(say_count > 0, "say messages should be non-empty");

    let guild_count: i64 = env.eval("return #_FakeChat.msgs.guild").unwrap();
    assert!(guild_count > 0, "guild messages should be non-empty");
}

#[cfg(feature = "client-wrath")]
#[test]
fn wrath_vendor_code_sets_default_chat_frame() {
    let env = crate::common::panel_fixtures::setup_env();
    let same: bool = env
        .eval("return ChatFrame1 ~= nil and DEFAULT_CHAT_FRAME == ChatFrame1")
        .unwrap();
    assert!(same, "ChatFrame.lua:6 sets DEFAULT_CHAT_FRAME");
}

/// _FakeChat:pick rotates through messages deterministically.
#[test]
fn fake_chat_pick_cycles_messages() {
    let env = env();
    env.exec(r#"ChatFrame1 = CreateFrame("Frame", "ChatFrame1", UIParent)"#)
        .unwrap();
    wow_ui_sim::lua_api::chat_init::show_chat_frame(&env);

    // Pick the same channel twice — should return different messages on the
    // second call (assuming at least 2 messages exist, which the data guarantees).
    let msg1: String = env.eval("return (_FakeChat:pick('general'))").unwrap();
    let msg2: String = env.eval("return (_FakeChat:pick('general'))").unwrap();
    assert_ne!(
        msg1, msg2,
        "successive picks should cycle to the next message"
    );
}

/// Each of the four tickers posts to ChatFrame1.
#[test]
fn fake_chat_tickers_add_their_messages_to_the_chat_frame() {
    let env = env();
    env.exec(
        r#"
        ChatFrame1 = CreateFrame("ScrollingMessageFrame", "ChatFrame1", UIParent)
        C_Timer.After = function(_, callback) callback() end
        C_Timer.NewTicker = function(_, callback) callback() end
        "#,
    )
    .unwrap();
    wow_ui_sim::lua_api::chat_init::show_chat_frame(&env);

    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name("ChatFrame1").unwrap();
    let messages = &sim.message_frames[&id].messages;
    assert_eq!(messages.len(), 4);
    assert!(messages[2].text.contains("says: Anyone else lagging?"));
}

/// The stock `Deprecated_ChatInfo.lua` replaces the global with a Lua function that calls the
/// member. The chat start leaves both functions as they are.
#[test]
fn chat_start_keeps_the_send_chat_message_functions() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        if not ChatFrame1 then CreateFrame("Frame", "ChatFrame1", UIParent) end
        Member = C_ChatInfo.SendChatMessage
        SendChatMessage = function(...) C_ChatInfo.SendChatMessage(...) end
        Global = SendChatMessage
        "#,
    )
    .unwrap();
    wow_ui_sim::lua_api::chat_init::show_chat_frame(&env);
    env.exec(
        r#"
        assert(C_ChatInfo.SendChatMessage == Member, "member replaced")
        assert(SendChatMessage == Global, "global replaced")
        assert(not pcall(coroutine.create, C_ChatInfo.SendChatMessage), "member is a Lua function")
        SendChatMessage("hello", "SAY")
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let sent: Vec<_> = state
        .message_log
        .iter()
        .map(|entry| entry.message.as_str())
        .collect();
    assert_eq!(sent, ["hello"]);
}
