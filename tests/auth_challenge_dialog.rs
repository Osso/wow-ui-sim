//! The client side of the challenge dialog, through the stock `Blizzard_AuthChallengeUI`.

use crate::common;

use common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;
use common::event_log;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::c_api::c_auth_challenge::{AuthChallengeReply, AuthChallengeValue};
use wow_ui_sim::lua_api::WowLuaEnv;

const TWO_INPUTS: &str = r#"
    A_Admin.SetAuthChallengeForm("Enter your code", { "Wrong code", "Try again" }, {
        { id = "code", label = "Code", maxLength = 6 },
        { id = "pin", label = "PIN", maxLength = 8, password = true },
    })
"#;

fn with_stock_dialog(check: impl FnOnce(&WowLuaEnv) + Send + 'static) {
    common::with_perf_lock(|| {
        common::with_timeout(240, || {
            with_blizzard_addon_smoke_shape(&[], &[], |env, _loaded| {
                clear_recorded_lua_errors(env);
                let loaded: bool = env
                    .eval(r#"return (C_AddOns.LoadAddOn("Blizzard_AuthChallengeUI"))"#)
                    .expect("load the challenge dialog");
                assert!(loaded);
                event_log::install(env);
                check(env);
                assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
            });
        });
    });
}

fn auth_events(env: &WowLuaEnv) -> Vec<String> {
    let mut events = event_log::take(env);
    events.retain(|event| event.starts_with("AUTH_CHALLENGE"));
    events
}

/// The shown child frames of the dialog, or "closed".
fn shown_screens(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        if not AuthChallengeFrame:IsShown() then return "closed" end
        local shown = {}
        for _, key in ipairs({ "WaitFrame", "InputFrame", "DeniedFrame", "ErrorFrame" }) do
            if AuthChallengeFrame[key]:IsShown() then shown[#shown + 1] = key end
        end
        return table.concat(shown, ",")
        "#,
    )
    .expect("read the shown screens")
}

fn click_button(env: &WowLuaEnv, screen: &str, text_global: &str) {
    env.exec(&format!(
        r#"
        for _, child in ipairs({{ AuthChallengeFrame.{screen}:GetChildren() }}) do
            if child:GetObjectType() == "Button" and child:GetText() == __secureenv.{text_global} then
                child:Click()
                return
            end
        end
        error("no button {text_global}")
        "#
    ))
    .expect("click a dialog button");
}

fn replies(env: &WowLuaEnv) -> Vec<AuthChallengeReply> {
    env.state().borrow().auth_challenge.replies.clone()
}

fn succeeded(env: &WowLuaEnv) -> bool {
    env.eval("return __secureenv.C_AuthChallenge.DidChallengeSucceed()")
        .expect("read the result")
}

fn check_two_input_form(env: &WowLuaEnv) {
    env.exec(
        r#"
        local form = AuthChallengeFrame.InputFrame
        assert(form.Prompt:GetText() == "Enter your code")
        assert(form.Error:IsShown() and form.Error:GetText() == "Wrong code|nTry again")
        assert(form.Input1.Label:GetText() == "Code" and form.Input2.Label:GetText() == "PIN")
        assert(form.Input1:GetMaxLetters() == 6 and form.Input2:GetMaxLetters() == 8)
        assert(not form.Input1:IsPassword() and form.Input2:IsPassword())
        assert(form.Input1:IsShown() and form.Input2:IsShown())
        assert(not form.Input3:IsShown() and not form.Input4:IsShown())
        "#,
    )
    .expect("check the form");
}

fn check_tab_wraps(env: &WowLuaEnv) {
    env.exec(
        r#"
        local form = AuthChallengeFrame.InputFrame
        form.Input1:SetFocus()
        local press = form.Input1:GetScript("OnTabPressed")
        press(form.Input1)
        assert(form.Input2:HasFocus(), "Tab selects the next input")
        press(form.Input2)
        assert(form.Input1:HasFocus(), "Tab wraps in the shown inputs")
        __secureenv.C_AuthChallenge.OnTabPressed(form.Input1, true)
        assert(form.Input2:HasFocus(), "Shift-Tab selects the previous input")
        "#,
    )
    .expect("move the focus");
}

fn check_submit(env: &WowLuaEnv) {
    env.exec(
        r#"
        AuthChallengeFrame.InputFrame.Input1:SetText("123456")
        AuthChallengeFrame.InputFrame.Input2:SetText("secret")
        "#,
    )
    .expect("type the values");
    click_button(env, "InputFrame", "BLIZZARD_CHALLENGE_SUBMIT");
    assert_eq!(shown_screens(env), "WaitFrame");
    let value = |input_id: &str, value: &str| AuthChallengeValue {
        input_id: input_id.to_string(),
        value: value.to_string(),
    };
    let expected = vec![value("code", "123456"), value("pin", "secret")];
    let sent = replies(env);
    assert!(sent == [AuthChallengeReply::Submitted(expected)]);
    let log_text = format!("{sent:?}");
    assert!(!log_text.contains("secret") && !log_text.contains("123456"));
    env.exec(r#"assert(AuthChallengeFrame.InputFrame.Input2:GetText() == "")"#)
        .expect("the boxes are empty after Submit");
}

post_wrath_ui_fixture! {
#[test]
fn stock_auth_challenge_dialog_submits_the_form_and_succeeds() {
    with_stock_dialog(|env| {
        env.exec("A_Admin.StartAuthChallenge()").expect("start");
        assert_eq!(shown_screens(env), "WaitFrame");
        env.exec("assert(AuthChallengeFrame.WaitFrame.AnimFrame.Anim:IsPlaying())")
            .expect("the spinner turns");
        env.exec(TWO_INPUTS).expect("form");
        assert_eq!(shown_screens(env), "InputFrame");
        check_two_input_form(env);
        check_tab_wraps(env);
        check_submit(env);
        assert_eq!(auth_events(env), Vec::<String>::new());

        env.exec("A_Admin.FinishAuthChallenge()").expect("finish");
        assert_eq!(shown_screens(env), "closed");
        assert!(succeeded(env));
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_FINISHED"]);
    });
}

#[test]
fn stock_auth_challenge_dialog_shows_a_denied_challenge_until_okay() {
    with_stock_dialog(|env| {
        env.exec("A_Admin.StartAuthChallenge()").expect("start");
        env.exec(r#"A_Admin.FinishAuthChallenge("DENIED")"#).expect("deny");
        assert_eq!(shown_screens(env), "DeniedFrame");
        assert!(!succeeded(env));
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_FINISHED"]);

        click_button(env, "DeniedFrame", "BLIZZARD_CHALLENGE_OKAY");
        assert_eq!(shown_screens(env), "closed");
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_FINISHED"]);
        assert!(replies(env).is_empty(), "the challenge is already over");
    });
}

#[test]
fn stock_auth_challenge_dialog_cancels_and_rejects_a_form_without_inputs() {
    with_stock_dialog(|env| {
        env.exec("A_Admin.StartAuthChallenge()").expect("start");
        click_button(env, "WaitFrame", "BLIZZARD_CHALLENGE_CANCEL");
        assert_eq!(shown_screens(env), "closed");
        assert!(replies(env) == [AuthChallengeReply::Cancelled]);
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_FINISHED"]);

        env.exec(r#"A_Admin.StartAuthChallenge() A_Admin.SetAuthChallengeForm("Empty", {}, {})"#)
            .expect("form without inputs");
        assert_eq!(shown_screens(env), "ErrorFrame");
        assert!(!succeeded(env));
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_FINISHED"]);
    });
}

#[test]
fn auth_challenge_refuses_a_bad_frame_and_tainted_callers() {
    with_stock_dialog(|env| {
        env.exec(
            r##"
            local ok, message = pcall(__secureenv.C_AuthChallenge.SetFrame, {})
            assert(not ok and message:find("Invalid challenge frame", 1, true), message)
            assert(select("#", __secureenv.C_AuthChallenge.SetFrame(nil)) == 0, "only a table counts")
            AuthChallengeFrame.DeniedFrame = {}
            A_Admin.StartAuthChallenge()
            assert(not AuthChallengeFrame:IsShown())
            "##,
        )
        .expect("bad frames");
        assert_eq!(auth_events(env), ["AUTH_CHALLENGE_UI_INVALID"]);
        let results: i32 = env
            .eval(
                r##"
                debug.setstacktaint("TestAddon")
                return select("#", __secureenv.C_AuthChallenge.DidChallengeSucceed())
                "##,
            )
            .expect("tainted call");
        assert_eq!(results, 0);
    });
}
}
