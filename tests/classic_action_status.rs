//! `ActionStatus` of the Classic `WorldFrame.xml` shows a message or the result of a
//! screenshot. On Mists, Era and Anniversary `Blizzard_UIParent` creates this frame before
//! `Blizzard_ActionStatus` creates its own, and the first frame keeps the global name.
//!
//! The first non-nil global stays: VERIFIED for Mists 5.5.4.70631 (clean-room answer 66, also
//! Retail, PTR and Forever), INFERRED for Era and Anniversary, for which no answer exists.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::common::panel_fixtures::setup_env;

/// Runs `action` on a hidden, half transparent frame and checks the text that it shows.
fn check_message(action: &str, text: &str) {
    setup_env()
        .exec(&format!(
            r#"
            ActionStatus:Hide()
            ActionStatusText:SetText("")
            ActionStatus:SetAlpha(0.25)
            ActionStatus.startTime = -1

            local before = GetTime()
            {action}

            assert(ActionStatus:IsShown(), "hidden")
            assert(ActionStatusText:GetText() == {text}, tostring(ActionStatusText:GetText()))
            assert(ActionStatus:GetAlpha() == 1, "alpha")
            assert(ActionStatus.startTime >= before and ActionStatus.startTime <= GetTime(), "time")
            "#
        ))
        .unwrap();
}

#[test]
fn screenshot_succeeded_shows_the_success_text() {
    check_message(r#"FireEvent("SCREENSHOT_SUCCEEDED")"#, "SCREENSHOT_SUCCESS");
}

#[test]
fn screenshot_failed_shows_the_failure_text() {
    check_message(r#"FireEvent("SCREENSHOT_FAILED")"#, "SCREENSHOT_FAILURE");
}

#[test]
fn a_direct_message_shows_its_text() {
    check_message(
        r#"ActionStatus_DisplayMessage("hello", true)"#,
        r#""hello""#,
    );
}
