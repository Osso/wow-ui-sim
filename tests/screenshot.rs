//! `Screenshot()`: `docs/specs/screenshot.md`.

use image::{Rgba, RgbaImage};
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::{ScreenshotRequest, WowLuaEnv};
use wow_ui_sim::screen::ScreenKind;

/// `log` gets each screenshot event name.
fn env_with_event_log() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    listen(&env);
    env
}

fn listen(env: &WowLuaEnv) {
    env.exec(
        r##"
        log = {}
        local frame = CreateFrame("Frame")
        for _, event in ipairs({
            "SCREENSHOT_STARTED", "SCREENSHOT_SUCCEEDED", "SCREENSHOT_FAILED",
            "GLUE_SCREENSHOT_STARTED", "GLUE_SCREENSHOT_SUCCEEDED", "GLUE_SCREENSHOT_FAILED",
        }) do
            pcall(frame.RegisterEvent, frame, event)
        end
        frame:SetScript("OnEvent", function(_, event, ...)
            table.insert(log, event .. ":" .. select("#", ...))
        end)
        "##,
    )
    .expect("listen for screenshot events");
}

fn hosted_env() -> WowLuaEnv {
    let env = env_with_event_log();
    env.set_screenshot_host();
    env
}

fn take_log(env: &WowLuaEnv) -> String {
    env.eval("local text = table.concat(log, ' '); log = {}; return text")
        .expect("read the event log")
}

fn call_screenshot(env: &WowLuaEnv) {
    let results: i32 = env
        .eval("return select('#', Screenshot('ignored', 2))")
        .expect("call Screenshot");
    assert_eq!(results, 0);
}

fn picture() -> RgbaImage {
    RgbaImage::from_pixel(4, 2, Rgba([200, 40, 10, 255]))
}

fn take_request(env: &WowLuaEnv) -> ScreenshotRequest {
    env.take_screenshot_request().expect("a pending screenshot")
}

/// Take the pending call and give it a picture.
fn complete_pending(env: &WowLuaEnv) {
    env.complete_screenshot(take_request(env), Ok(&picture()));
}

/// The saved file names, sorted.
fn saved_files(env: &WowLuaEnv) -> Vec<String> {
    let directory = env.state().borrow().session_wtf_path.join("Screenshots");
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|entry| {
            let name = entry.expect("screenshot entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn a_call_starts_at_once_and_reports_after_the_save() {
    let env = hosted_env();

    call_screenshot(&env);
    assert_eq!(take_log(&env), "SCREENSHOT_STARTED:0");

    complete_pending(&env);
    assert_eq!(take_log(&env), "", "no result inside the save");
    env.process_timers().expect("process timers");

    assert_eq!(take_log(&env), "SCREENSHOT_SUCCEEDED:0");
    let files = saved_files(&env);
    assert_eq!(files.len(), 1);
    assert!(files[0].starts_with("WoWScrnShot_"), "{files:?}");
    assert!(files[0].ends_with(".jpg"), "{files:?}");
}

#[test]
fn a_timer_pass_keeps_the_call_of_a_host_until_it_is_taken() {
    let env = hosted_env();
    call_screenshot(&env);
    take_log(&env);

    env.process_timers().expect("process timers");

    assert_eq!(take_log(&env), "");
    assert!(env.take_screenshot_request().is_some());
}

#[test]
fn without_a_host_the_call_fails_at_the_next_timer_pass() {
    let env = env_with_event_log();

    call_screenshot(&env);
    assert_eq!(take_log(&env), "SCREENSHOT_STARTED:0");
    env.process_timers().expect("process timers");

    assert_eq!(take_log(&env), "SCREENSHOT_FAILED:0");
    assert_eq!(saved_files(&env), Vec::<String>::new());
}

#[test]
fn a_host_that_has_no_picture_reports_the_failure() {
    let env = hosted_env();
    call_screenshot(&env);
    take_log(&env);

    env.complete_screenshot(take_request(&env), Err("no GPU".to_string()));
    env.process_timers().expect("process timers");

    assert_eq!(take_log(&env), "SCREENSHOT_FAILED:0");
}

#[test]
fn a_second_call_replaces_a_call_that_no_host_took() {
    let env = hosted_env();

    call_screenshot(&env);
    call_screenshot(&env);
    assert_eq!(take_log(&env), "SCREENSHOT_STARTED:0 SCREENSHOT_STARTED:0");

    complete_pending(&env);
    assert!(env.take_screenshot_request().is_none());
    env.process_timers().expect("process timers");

    assert_eq!(take_log(&env), "SCREENSHOT_SUCCEEDED:0");
    assert_eq!(saved_files(&env).len(), 1);
}

#[test]
fn a_call_after_the_host_took_one_makes_its_own_picture() {
    let env = hosted_env();
    call_screenshot(&env);
    let first = take_request(&env);
    call_screenshot(&env);
    take_log(&env);

    env.complete_screenshot(first, Ok(&picture()));
    complete_pending(&env);
    env.process_timers().expect("process timers");

    assert_eq!(
        take_log(&env),
        "SCREENSHOT_SUCCEEDED:0 SCREENSHOT_SUCCEEDED:0"
    );
    assert_eq!(saved_files(&env).len(), 2, "no file is overwritten");
}

#[test]
fn the_format_cvar_of_the_call_selects_the_file_type() {
    for (format, extension, magic) in [
        ("PNG", ".png", &b"\x89PNG"[..]),
        ("jpg", ".jpg", &b"\xff\xd8"[..]),
        ("Tga", ".tga", &[0, 0][..]),
    ] {
        let env = hosted_env();
        // The rounds share the directory of the process.
        let earlier = saved_files(&env);
        env.exec(&format!("SetCVar('screenshotFormat', '{format}')"))
            .expect("set the format");
        call_screenshot(&env);
        env.exec("SetCVar('screenshotFormat', 'jpeg')")
            .expect("change the format after the call");

        complete_pending(&env);

        let mut files = saved_files(&env);
        files.retain(|name| !earlier.contains(name));
        assert_eq!(files.len(), 1, "{format}: {files:?}");
        assert!(files[0].ends_with(extension), "{format}: {files:?}");
        let directory = env.state().borrow().session_wtf_path.join("Screenshots");
        let bytes = std::fs::read(directory.join(&files[0])).expect("read the screenshot");
        assert!(bytes.starts_with(magic), "{format}");
    }
}

#[test]
fn a_cvar_value_that_is_not_accepted_fails_the_call() {
    for (name, value) in [("screenshotFormat", "bmp"), ("screenshotQuality", "11")] {
        let env = hosted_env();
        env.exec(&format!("SetCVar('{name}', '{value}')"))
            .expect("set the CVar");
        call_screenshot(&env);
        take_log(&env);

        complete_pending(&env);
        env.process_timers().expect("process timers");

        assert_eq!(take_log(&env), "SCREENSHOT_FAILED:0", "{name}={value}");
        assert_eq!(saved_files(&env), Vec::<String>::new());
    }
}

#[test]
fn a_glue_screen_sends_only_glue_events() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.state().borrow_mut().set_screen_kind(ScreenKind::Login);
    listen(&env);
    env.set_screenshot_host();

    call_screenshot(&env);
    complete_pending(&env);
    env.process_timers().expect("process timers");

    let mainline = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let expected = if mainline {
        "GLUE_SCREENSHOT_STARTED:0 GLUE_SCREENSHOT_SUCCEEDED:0"
    } else {
        "GLUE_SCREENSHOT_SUCCEEDED:0"
    };
    assert_eq!(take_log(&env), expected);
}

#[test]
fn print_screen_is_bound_to_screenshot() {
    let env = hosted_env();
    crate::common::declare_bindings(&env, r#"<Binding name="SCREENSHOT">Screenshot()</Binding>"#);
    let key: String = env
        .eval("return (GetBindingKey('SCREENSHOT'))")
        .expect("read the binding");
    assert_eq!(key, "PRINTSCREEN");

    env.send_key_press("PRINTSCREEN", None)
        .expect("press Print Screen");

    assert_eq!(take_log(&env), "SCREENSHOT_STARTED:0");
    assert!(env.take_screenshot_request().is_some());
}
