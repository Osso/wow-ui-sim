//! No-timeout StartRequest probes for `Blizzard_AsyncRequest`.

use crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;

const ROOT: &str = "Blizzard_AsyncRequest";

#[test]
fn start_request_without_timeout_skips_timer_creation() {
    with_blizzard_addon_smoke_shape(&[ROOT], &[], |env, _loaded| {
        let timer_count_before_start = timer_count(env);

        let (timer_after_start_is_nil, running_after_start): (bool, bool) = env
            .eval(
                r#"
                NoTimeoutResponses = 0
                NoTimeoutRequest = AsyncRequests:CreateAsyncRequest({
                    requestFunction = function() end,
                    responseEventName = "PLAYER_LOGIN",
                    responseEventCallback = function()
                        NoTimeoutResponses = NoTimeoutResponses + 1
                    end,
                })

                NoTimeoutRequest:StartRequest()
                return NoTimeoutRequest.timeoutTimer == nil, NoTimeoutRequest.isRunning
                "#,
            )
            .expect("no-timeout start must run cleanly");
        // Counted before the response: other addons start timers at PLAYER_LOGIN.
        assert_eq!(
            timer_count(env),
            timer_count_before_start,
            "StartRequest without timeoutSeconds must not create a timer"
        );

        let (responses, running, registered, timer_is_nil): (i32, bool, bool, bool) = env
            .eval(
                r#"
                A_Admin.FireEvent("PLAYER_LOGIN")
                return NoTimeoutResponses,
                       NoTimeoutRequest.isRunning,
                       NoTimeoutRequest:IsEventRegistered("PLAYER_LOGIN"),
                       NoTimeoutRequest.timeoutTimer == nil
                "#,
            )
            .expect("no-timeout response must run cleanly");
        assert_no_timeout_path_probe((
            responses,
            timer_after_start_is_nil,
            running_after_start,
            running,
            registered,
            timer_is_nil,
        ));
    });
}

fn timer_count(env: &wow_ui_sim::lua_api::WowLuaEnv) -> usize {
    env.state().borrow().rilua_timers.len()
}

type NoTimeoutPathProbe = (i32, bool, bool, bool, bool, bool);

fn assert_no_timeout_path_probe(probe: NoTimeoutPathProbe) {
    let (
        response_count,
        timeout_timer_after_start_is_nil,
        running_after_start,
        is_running,
        is_event_registered,
        timeout_timer_after_response_is_nil,
    ) = probe;

    assert_eq!(response_count, 1, "response callback must run exactly once");
    assert!(
        timeout_timer_after_start_is_nil,
        "StartRequest without timeoutSeconds must leave timeoutTimer nil"
    );
    assert!(running_after_start, "StartRequest must set isRunning");
    assert!(!is_running, "response event must stop the async request");
    assert!(
        !is_event_registered,
        "response event must unregister the response event"
    );
    assert!(
        timeout_timer_after_response_is_nil,
        "response event must leave timeoutTimer nil"
    );
}
