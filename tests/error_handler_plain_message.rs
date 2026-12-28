//! The error handler gets the message alone; the simulator record keeps context and traceback.

use wow_ui_sim::{loader::load_addon, lua_api::WowLuaEnv};

fn env_with_messages() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("Messages = {} seterrorhandler(function(text) Messages[#Messages + 1] = text end)")
        .expect("error handler");
    env
}

fn env_after_script_error() -> WowLuaEnv {
    let env = env_with_messages();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "PlainMessageFrame")
        frame:RegisterEvent("PLAYER_LOGIN")
        frame:SetScript("OnEvent", function()
            error("script failed")
        end)
        "#,
    )
    .unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    env
}

fn env_after_timer_error() -> WowLuaEnv {
    let env = env_with_messages();
    env.exec(
        r#"
        C_Timer.After(0, function()
            error("timer failed")
        end)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env
}

fn env_after_load_error() -> WowLuaEnv {
    let env = env_with_messages();
    let root = tempfile::tempdir().unwrap();
    let addon = root.path().join("PlainMessageProbe");
    std::fs::create_dir_all(&addon).unwrap();
    let toc = addon.join("PlainMessageProbe.toc");
    std::fs::write(&toc, "Broken.lua\n").unwrap();
    std::fs::write(addon.join("Broken.lua"), "error(\"load failed\")\n").unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env
}

fn only_message(env: &WowLuaEnv) -> String {
    env.eval("assert(#Messages == 1, #Messages) return Messages[1]")
        .unwrap()
}

/// The first line and the traceback of the only record.
fn only_record(env: &WowLuaEnv) -> (String, String) {
    let records = env.state().borrow().lua_errors.clone();
    assert_eq!(records.len(), 1, "{records:?}");
    let (headline, stack) = records[0]
        .split_once("\nstack traceback:\n")
        .expect("record with a traceback");
    (headline.to_owned(), stack.to_owned())
}

#[test]
fn a_script_error_gives_the_handler_the_message_alone() {
    let message = only_message(&env_after_script_error());
    assert_eq!(message, "(string):5: script failed");
}

#[test]
fn a_timer_error_gives_the_handler_the_message_alone() {
    let message = only_message(&env_after_timer_error());
    assert_eq!(message, "(string):3: timer failed");
}

#[test]
fn a_load_error_gives_the_handler_the_message_alone() {
    let message = only_message(&env_after_load_error());
    assert!(message.ends_with("Broken.lua:1: load failed"), "{message}");
}

#[test]
fn the_record_of_a_script_error_keeps_context_and_traceback() {
    let (headline, stack) = only_record(&env_after_script_error());
    assert!(
        headline.starts_with("[OnEvent] frame=PlainMessageFrame addon=__BuiltIn"),
        "{headline}"
    );
    assert!(
        headline.ends_with(": (string):5: script failed"),
        "{headline}"
    );
    assert!(
        stack.contains("(string):5: in function <(string):4>"),
        "{stack}"
    );
}

#[test]
fn the_record_of_a_timer_error_keeps_the_traceback() {
    let (headline, stack) = only_record(&env_after_timer_error());
    assert_eq!(headline, "(string):3: timer failed");
    assert!(
        stack.contains("(string):3: in function <(string):2>"),
        "{stack}"
    );
}

/// A file error is reported after the unwind, so the record has the stack of the reporter.
#[test]
fn the_record_of_a_load_error_keeps_the_traceback() {
    let (headline, _) = only_record(&env_after_load_error());
    assert!(
        headline.ends_with("Broken.lua:1: load failed"),
        "{headline}"
    );
}
