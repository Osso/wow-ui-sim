#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_class_trial_top_level_frames_are_defined(env: &WowLuaEnv) {

    let frames_present: bool = env
        .eval(
            "return _G.ClassTrialThanksForPlayingDialog ~= nil \
                and _G.ExpansionTrialThanksForPlayingDialog ~= nil \
                and _G.ClassTrialTimerDisplay ~= nil",
        )
        .expect("frame query should succeed");
    assert!(
        frames_present,
        "ClassTrialThanksForPlayingDialog, ExpansionTrialThanksForPlayingDialog, ClassTrialTimerDisplay should be defined after load"
    );

    let mixins_present: bool = env
        .eval(
            "return type(ClassTrialDialogMixin) == 'table' \
                and type(ExpansionTrialDialogMixin) == 'table' \
                and type(ClassTrialTimerDisplayMixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_ClassTrial mixin tables should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn class_trial_timer_display_show_and_hide_run_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("ClassTrialTimerDisplay:Show(); ClassTrialTimerDisplay:Hide()")
        .expect("ClassTrialTimerDisplay Show/Hide should run");

    let unexpected_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        unexpected_errors.is_empty(),
        "ClassTrialTimerDisplay Show/Hide emitted Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn class_trial_timer_displays_supplied_deadline(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetManualClock(10)
        A_Admin.SetClassTrialState(false, 0)
        ClassTrialTimerDisplay:CheckShowTimer()
        assert(not ClassTrialTimerDisplay:IsShown())

        A_Admin.SetClassTrialState(true, 130)
        ClassTrialTimerDisplay:CheckShowTimer()
        assert(ClassTrialTimerDisplay:IsShown())
        assert(ClassTrialTimerDisplay.TimerText:GetText() ==
            CLASS_TRIAL_TIMER_DIALOG_TEXT_HAS_REMAINING_TIME:format(
                SecondsToTime(120, false, true, 1, true)))

        A_Admin.SetClassTrialState(true, 250)
        ClassTrialTimerDisplay:CheckShowTimer()
        assert(ClassTrialTimerDisplay.TimerText:GetText() ==
            CLASS_TRIAL_TIMER_DIALOG_TEXT_HAS_REMAINING_TIME:format(
                SecondsToTime(240, false, true, 1, true)))

        A_Admin.AdvanceTime(10)
        assert(ClassTrialTimerDisplay.TimerText:GetText() ==
            CLASS_TRIAL_TIMER_DIALOG_TEXT_HAS_REMAINING_TIME:format(
                SecondsToTime(230, false, true, 1, true)))
        "#,
    )
    .expect("class-trial timer should use the supplied logout deadline");
}
}

 prefork_full_ui_case! {
fn original_class_trial_boost_button_tracks_supplied_availability(env: &WowLuaEnv) {
    for (available, label) in [(true, "CLASS_TRIAL_THANKS_DIALOG_APPLY_BOOST_BUTTON"), (false, "CLASS_TRIAL_THANKS_DIALOG_BUY_BOOST_BUTTON")] {
        env.exec(&format!("A_Admin.SetClassTrialHasRequiredBoost({available})")).unwrap();
        env.fire_event("PRODUCT_DISTRIBUTIONS_UPDATED").unwrap();
        let text: String = env.eval("return ClassTrialThanksForPlayingDialog.BuyCharacterBoostButton:GetText()").unwrap();
        let expected: String = env.eval(&format!("return {label}")).unwrap();
        assert_eq!(text, expected);
    }
}
}
