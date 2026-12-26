//! `ActionStatus` of `FrameXML/WorldFrame.xml` shows the result of a screenshot.
#![cfg(feature = "client-wrath")]

use crate::common::panel_fixtures::setup_env;

fn check_result(event: &str, text: &str) {
    setup_env()
        .exec(&format!(
            r#"
            ActionStatus:Hide()
            ActionStatusText:SetText("")
            ActionStatus:SetAlpha(0.25)
            ActionStatus.startTime = -1

            local before = GetTime()
            FireEvent("{event}")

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
    check_result("SCREENSHOT_SUCCEEDED", "SCREENSHOT_SUCCESS");
}

#[test]
fn screenshot_failed_shows_the_failure_text() {
    check_result("SCREENSHOT_FAILED", "SCREENSHOT_FAILURE");
}
