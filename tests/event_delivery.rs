//! `SimState.events` reaches Lua listeners at the next timer pass.

use crate::common::event_log;
use wow_ui_sim::event::{Event, EventArg};
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    event_log::install(&env);
    env
}

fn queue(env: &WowLuaEnv, name: &str, args: Vec<EventArg>) {
    env.state().borrow_mut().events.push(Event {
        name: name.to_string(),
        args,
    });
}

#[test]
fn queued_events_arrive_once_in_order_at_the_next_timer_pass() {
    let env = env();
    queue(&env, "FRIENDLIST_UPDATE", vec![]);
    queue(
        &env,
        "GUILD_MOTD",
        vec![EventArg::String("Raid at 8".into())],
    );
    queue(&env, "GUILD_ROSTER_UPDATE", vec![EventArg::Boolean(false)]);
    assert!(event_log::take(&env).is_empty());

    env.process_timers().unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            "FRIENDLIST_UPDATE",
            "GUILD_MOTD|Raid at 8",
            "GUILD_ROSTER_UPDATE|false"
        ]
    );

    env.process_timers().unwrap();
    assert!(event_log::take(&env).is_empty());
}

#[test]
fn an_event_queued_by_a_listener_waits_for_the_next_pass() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('FRIENDLIST_UPDATE')
        frame:SetScript('OnEvent', function() C_FriendList.ShowFriends() end)
        C_FriendList.ShowFriends()
        "#,
    )
    .unwrap();

    for _ in 0..3 {
        env.process_timers().unwrap();
        assert_eq!(event_log::take(&env), ["FRIENDLIST_UPDATE"]);
    }
}

/// The other clients accept every event name.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn an_event_the_client_does_not_know_is_not_sent() {
    let env = env();
    queue(&env, "SIMULATOR_ONLY_EVENT", vec![]);
    env.process_timers().unwrap();

    assert!(event_log::take(&env).is_empty());
    assert!(env.state().borrow().events.is_empty());
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn a_classic_client_does_not_receive_a_mainline_event() {
    let env = env();
    queue(&env, "ANIMA_DIVERSION_CLOSE", vec![]);
    env.process_timers().unwrap();

    assert!(event_log::take(&env).is_empty());
}

#[test]
fn advancing_the_manual_clock_delivers_queued_events() {
    let env = env();
    // The first tick also sends the usability of the new player's actions.
    env.exec("A_Admin.SetManualClock(0); A_Admin.AdvanceTime(1)")
        .unwrap();
    event_log::take(&env);

    env.exec("C_FriendList.ShowFriends()").unwrap();
    assert!(event_log::take(&env).is_empty());

    env.exec("A_Admin.AdvanceTime(1)").unwrap();
    assert_eq!(event_log::take(&env), ["FRIENDLIST_UPDATE"]);
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn startup_event_queue_becomes_quiet(env: &WowLuaEnv) {
    for _ in 0..5 {
        env.process_timers().expect("run timers");
        env.fire_on_update(0.1).expect("run OnUpdate");
    }
    env.process_timers().expect("run timers");

    let names: Vec<String> = {
        let mut state = env.state().borrow_mut();
        state.events.drain().into_iter().map(|event| event.name).collect()
    };
    assert!(names.is_empty(), "events still queued after startup: {names:?}");
}
}
