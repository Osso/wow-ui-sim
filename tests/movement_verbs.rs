//! Integration tests for `src/lua_api/globals/movement_verbs.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    event_log::install(&env);
    env
}

#[test]
fn move_forward_start_flips_moving_and_fires_event() {
    let env = env();
    env.exec("MoveForwardStart()").unwrap();
    assert!(env.state().borrow().player.movement.moving);
    assert_eq!(event_log::take(&env), ["PLAYER_STARTED_MOVING"]);
}

#[test]
fn move_forward_stop_flips_moving_and_fires_event() {
    let env = env();
    env.state().borrow_mut().player.movement.moving = true;
    env.exec("MoveForwardStop()").unwrap();
    assert!(!env.state().borrow().player.movement.moving);
    assert_eq!(event_log::take(&env), ["PLAYER_STOPPED_MOVING"]);
}

#[test]
fn start_stop_cycle_toggles_flag() {
    let env = env();
    env.exec(
        "MoveForwardStart()
         MoveForwardStop()
         MoveForwardStart()",
    )
    .unwrap();
    assert!(env.state().borrow().player.movement.moving);
    assert_eq!(
        event_log::take(&env),
        [
            "PLAYER_STARTED_MOVING",
            "PLAYER_STOPPED_MOVING",
            "PLAYER_STARTED_MOVING"
        ]
    );
}

#[test]
fn a_repeated_start_sends_one_event() {
    let env = env();
    env.exec("MoveForwardStart() MoveForwardStart()").unwrap();
    assert_eq!(event_log::take(&env), ["PLAYER_STARTED_MOVING"]);
}

#[test]
fn mouse_look_lasts_until_each_mode_ends() {
    let env = env();
    env.exec(
        r##"
        assert(not IsMouselooking())
        TurnOrActionStop()
        assert(select("#", TurnOrActionStart()) == 0 and IsMouselooking())
        MouselookStart()
        TurnOrActionStop()
        assert(IsMouselooking(), "the other mode goes on")
        MouselookStop()
        assert(not IsMouselooking())
        "##,
    )
    .unwrap();
    assert_eq!(
        event_log::take(&env),
        ["PLAYER_STARTED_TURNING", "PLAYER_STOPPED_TURNING"]
    );
}
