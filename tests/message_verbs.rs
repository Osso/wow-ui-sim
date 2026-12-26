//! Integration tests for `src/lua_api/globals/message_verbs.rs`.

use crate::common::event_log;
use wow_ui_sim::client_profile::{self, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

/// Join a party and subscribe `prefix` where the client has subscriptions.
fn listen_in_party(env: &WowLuaEnv, prefix: &str) {
    env.state().borrow_mut().party_group_active = true;
    env.exec(&format!(
        "if C_ChatInfo and C_ChatInfo.RegisterAddonMessagePrefix then \
         C_ChatInfo.RegisterAddonMessagePrefix('{prefix}') end"
    ))
    .unwrap();
    event_log::install(env);
}

/// Send an addon message with the function of the client. `arguments` is Lua text.
fn send_addon_message(env: &WowLuaEnv, arguments: &str) {
    let function = if cfg!(modern_retail_api) {
        "C_ChatInfo.SendAddonMessage"
    } else {
        "SendAddonMessage"
    };
    env.exec(&format!("{function}({arguments})")).unwrap();
}

/// The `CHAT_MSG_ADDON` line for a message the player sent to `channel`.
fn own_addon_line(env: &WowLuaEnv, text: &str, channel: &str) -> String {
    let player: String = env.eval("return UnitName('player')").unwrap();
    if client_profile::ACTIVE == ClientProfile::Wrath {
        return format!("CHAT_MSG_ADDON|MYADDON|{text}|{channel}|{player}");
    }
    let realm: String = env.eval("return GetNormalizedRealmName()").unwrap();
    let sender = format!("{player}-{realm}");
    let target = if channel == "WHISPER" { &sender } else { "" };
    format!("CHAT_MSG_ADDON|MYADDON|{text}|{channel}|{sender}|{target}|0|0||0")
}

// ── CancelAuction ─────────────────────────────────────────────────────────────
// The classic clients replace this verb with the auction house model
// (tests/classic_auction_house.rs).

#[test]
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
fn cancel_auction_delivers_the_event_with_the_index_arg() {
    let env = env();
    event_log::install(&env);
    env.exec("CancelAuction(42)").unwrap();
    env.process_timers().unwrap();
    assert_eq!(event_log::take(&env), ["AUCTION_CANCELED|42"]);
}

#[test]
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
fn cancel_auction_without_index_still_delivers() {
    let env = env();
    event_log::install(&env);
    env.exec("CancelAuction()").unwrap();
    env.process_timers().unwrap();
    assert_eq!(event_log::take(&env), ["AUCTION_CANCELED"]);
}

// ── SendAddonMessage ──────────────────────────────────────────────────────────

#[test]
fn send_addon_message_logs_entry_and_returns_to_the_party() {
    let env = env();
    listen_in_party(&env, "MYADDON");
    send_addon_message(&env, r#""MYADDON", "hello", "PARTY", """#);
    {
        let st = env.state().borrow();
        let entry = st
            .message_log
            .last()
            .expect("message_log must have the entry");
        assert_eq!(entry.kind, "addon");
        assert_eq!(entry.prefix, "MYADDON");
        assert_eq!(entry.message, "hello");
        assert_eq!(entry.channel, "PARTY");
    }
    assert!(event_log::take(&env).is_empty(), "the echo arrives later");

    env.process_timers().unwrap();
    assert_eq!(
        event_log::take(&env),
        [own_addon_line(&env, "hello", "PARTY")]
    );
}

#[test]
fn a_whisper_to_another_player_does_not_return() {
    let env = env();
    listen_in_party(&env, "MYADDON");
    send_addon_message(&env, r#""MYADDON", "ping", "WHISPER", "Bob""#);
    assert_eq!(
        env.state().borrow().message_log.last().unwrap().target,
        "Bob"
    );
    assert_eq!(event_log::count_after_pass(&env, "CHAT_MSG_ADDON"), 0);
}

#[test]
fn a_whisper_to_oneself_returns() {
    let env = env();
    listen_in_party(&env, "MYADDON");
    send_addon_message(&env, r#""MYADDON", "me", "WHISPER", UnitName("player")"#);
    env.process_timers().unwrap();
    assert_eq!(
        event_log::take(&env),
        [own_addon_line(&env, "me", "WHISPER")]
    );
}

#[test]
fn party_and_guild_messages_need_membership() {
    let env = env();
    listen_in_party(&env, "MYADDON");
    {
        let mut sim = env.state().borrow_mut();
        sim.party_group_active = false;
        sim.world.guild_name = None;
    }
    send_addon_message(&env, r#""MYADDON", "a", "PARTY""#);
    send_addon_message(&env, r#""MYADDON", "b", "GUILD""#);
    assert_eq!(event_log::count_after_pass(&env, "CHAT_MSG_ADDON"), 0);
}

#[test]
fn an_unregistered_prefix_is_delivered_only_without_subscriptions() {
    let env = env();
    listen_in_party(&env, "MYADDON");
    send_addon_message(&env, r#""OTHER", "x", "PARTY""#);
    let expected = usize::from(client_profile::ACTIVE == ClientProfile::Wrath);
    assert_eq!(
        event_log::count_after_pass(&env, "CHAT_MSG_ADDON"),
        expected
    );
}

// ── SendChatMessage ───────────────────────────────────────────────────────────

#[test]
fn send_chat_message_logs_entry_without_firing_event() {
    let env = env();
    let events_before = env.state().borrow().events.pending().len();
    env.exec(r#"SendChatMessage("hi there", "SAY", nil, "")"#)
        .unwrap();
    let st = env.state().borrow();
    assert_eq!(
        st.events.pending().len(),
        events_before,
        "SendChatMessage must not queue an inbound event"
    );
    let entry = st.message_log.last().expect("message log updated");
    assert_eq!(entry.kind, "chat");
    assert_eq!(entry.message, "hi there");
    assert_eq!(entry.channel, "SAY");
}

#[test]
fn send_chat_message_whisper_preserves_target() {
    let env = env();
    env.exec(r#"SendChatMessage("secret", "WHISPER", nil, "Bob")"#)
        .unwrap();
    let st = env.state().borrow();
    let entry = st.message_log.last().unwrap();
    assert_eq!(entry.target, "Bob");
}

// ── Sequential log ordering ───────────────────────────────────────────────────

#[test]
fn multiple_messages_append_in_order() {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    env.exec(
        r#"SendChatMessage("one", "SAY")
           SendChatMessage("two", "SAY")"#,
    )
    .unwrap();
    send_addon_message(&env, r#""X", "three", "PARTY""#);
    let st = env.state().borrow();
    assert_eq!(st.message_log.len(), 3);
    assert_eq!(st.message_log[0].message, "one");
    assert_eq!(st.message_log[1].message, "two");
    assert_eq!(st.message_log[2].message, "three");
    assert_eq!(st.message_log[2].kind, "addon");
}

// ── Away and Busy status ─────────────────────────────────────────────────────

/// The status events since the last call, as `NAME|first argument`.
fn status_events(env: &WowLuaEnv) -> Vec<String> {
    event_log::take(env)
        .iter()
        .filter(|line| {
            line.starts_with("CHAT_MSG_SYSTEM|") || line.starts_with("PLAYER_FLAGS_CHANGED|")
        })
        .map(|line| line.split('|').take(2).collect::<Vec<_>>().join("|"))
        .collect()
}

/// The system line of the GlobalStrings row `key`, with `text` (a Lua expression).
fn system_line(env: &WowLuaEnv, key: &str, text: &str) -> String {
    env.eval(&format!(
        "return 'CHAT_MSG_SYSTEM|' .. string.format({key}, {text})"
    ))
    .unwrap()
}

fn assert_status(env: &WowLuaEnv, send: &str, lines: &[(&str, &str)], units: &[&str]) {
    env.exec(send).unwrap();
    let mut expected: Vec<String> = lines
        .iter()
        .map(|(key, text)| system_line(env, key, text))
        .collect();
    expected.extend(
        units
            .iter()
            .map(|unit| format!("PLAYER_FLAGS_CHANGED|{unit}")),
    );
    assert_eq!(status_events(env), expected, "{send}");
}

#[test]
fn a_dnd_message_turns_busy_on_and_an_empty_one_turns_it_off() {
    let env = env();
    env.exec("Echoed = 0; ChatFrame1 = { AddMessage = function() Echoed = Echoed + 1 end }")
        .unwrap();
    event_log::install(&env);
    assert_status(
        &env,
        "SendChatMessage('raiding', 'DND')",
        &[("MARKED_DND", "'raiding'")],
        &["player"],
    );
    env.exec("assert(UnitIsDND('player') and not UnitIsDND('party1') and not UnitIsDND('npc'))")
        .unwrap();
    if cfg!(not(feature = "client-wrath")) {
        env.exec("assert(IsChatDND() and not IsChatAFK())").unwrap();
    }
    assert_status(
        &env,
        "SendChatMessage('still raiding', 'DND')",
        &[("MARKED_DND", "'still raiding'")],
        &[],
    );
    assert_status(
        &env,
        "SendChatMessage('', 'DND')",
        &[("CLEARED_DND", "nil")],
        &["player"],
    );
    env.exec("assert(not UnitIsDND('player') and Echoed == 0)")
        .unwrap();
    assert_status(
        &env,
        "SendChatMessage('', 'DND')",
        &[("MARKED_DND", "DEFAULT_DND_MESSAGE")],
        &["player"],
    );
}

#[test]
fn away_and_busy_exclude_each_other_and_report_each_own_unit() {
    let env = env();
    env.exec("SetCVar('autoClearAFK', '1'); TargetUnit('player'); SendChatMessage('', 'DND')")
        .unwrap();
    event_log::install(&env);
    let own = ["player", "target"];
    assert_status(
        &env,
        "SendChatMessage('lunch', 'AFK')",
        &[("CLEARED_DND", "nil"), ("MARKED_AFK_MESSAGE", "'lunch'")],
        &own,
    );
    assert_status(&env, "SendChatMessage('dinner', 'AFK')", &[], &[]);
    assert_status(
        &env,
        "SendChatMessage('pull', 'DND')",
        &[("CLEARED_AFK", "nil"), ("MARKED_DND", "'pull'")],
        &own,
    );
    env.exec(
        "SetCVar('autoClearAFK', '0'); SendChatMessage('', 'DND'); SendChatMessage('', 'AFK')",
    )
    .unwrap();
    status_events(&env);
    assert_status(
        &env,
        "SendChatMessage('pull', 'DND')",
        &[("MARKED_DND", "'pull'")],
        &own,
    );
    env.exec("assert(UnitIsAFK('target') and UnitIsDND('target'))")
        .unwrap();
}
