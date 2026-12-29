//! The error handler gets the message alone; the simulator record keeps context and traceback.

use wow_ui_sim::client_profile::ACTIVE;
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

fn env_after_load_error(script: &str) -> WowLuaEnv {
    let env = env_with_messages();
    let root = tempfile::tempdir().unwrap();
    let addon = root.path().join("PlainMessageProbe");
    std::fs::create_dir_all(&addon).unwrap();
    let toc = addon.join("PlainMessageProbe.toc");
    std::fs::write(&toc, "Broken.lua\n").unwrap();
    std::fs::write(addon.join("Broken.lua"), script).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env
}

fn only_message(env: &WowLuaEnv) -> String {
    env.exec("assert(#Messages == 1, #Messages)").unwrap();
    env.eval("return Messages[1]").unwrap()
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
    let message = only_message(&env_after_load_error("error('load failed')"));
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

#[test]
fn the_record_of_a_load_error_keeps_the_traceback() {
    let (headline, stack) = only_record(&env_after_load_error("error('load failed')"));
    assert!(
        headline.ends_with("Broken.lua:1: load failed"),
        "{headline}"
    );
    assert!(stack.contains("Broken.lua:1: in main chunk"), "{stack}");
}

/// VERIFIED (clean-room answer 410): Retail, PTR and Forever hide a number without a position,
/// Mists gives its text. INFERRED: the other clients do as Mists.
fn number_message() -> &'static str {
    if ACTIVE.shares_retail_12_api() {
        "UNKNOWN ERROR"
    } else {
        "42"
    }
}

const ERROR_VALUES: &str = r##"
    Cases = {
        { "text", 0, "text" },
        { "text", 1, "(string):18: text" },
        { 42, 0, NumberMessage },
        { 42, 1, "(string):18: 42" },
        { true, 0, "UNKNOWN ERROR" },
        { false, 1, "UNKNOWN ERROR" },
        { {}, 1, "UNKNOWN ERROR" },
        { nil, 1, "UNKNOWN ERROR" },
    }
    ArgumentCount = {}
    seterrorhandler(function(...)
        Messages[#Messages + 1] = ...
        ArgumentCount[#ArgumentCount + 1] = select("#", ...)
        return "ignored"
    end)
    function Raise(case) error(case[1], case[2]) end
    function CheckMessages(path)
        assert(#Messages == #Cases, path .. " reported " .. #Messages)
        for index, case in ipairs(Cases) do
            assert(Messages[index] == case[3], path .. index .. ": " .. tostring(Messages[index]))
            assert(ArgumentCount[index] == 1, path .. index)
        end
        Messages, ArgumentCount = {}, {}
    end
"##;

#[test]
fn every_error_value_reaches_the_handler_as_one_string() {
    let env = env_with_messages();
    env.exec(&format!("NumberMessage = {:?}", number_message()))
        .unwrap();
    env.exec(ERROR_VALUES).unwrap();
    env.exec(
        r##"
        for _, case in ipairs(Cases) do
            local frame = CreateFrame("Frame", nil, UIParent)
            frame:Hide()
            frame:SetScript("OnShow", function() Raise(case) end)
            frame:Show()
        end
        CheckMessages("script ")
        for _, case in ipairs(Cases) do
            assert(select("#", securecallfunction(Raise, case)) == 0)
        end
        CheckMessages("securecallfunction ")
        for _, case in ipairs(Cases) do
            C_Timer.After(0, function() Raise(case) end)
        end
        "##,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("CheckMessages('timer ')").unwrap();
}

#[test]
fn a_table_error_of_an_addon_file_is_an_unknown_error_for_the_handler() {
    let env = env_after_load_error("error({})");
    assert_eq!(only_message(&env), "UNKNOWN ERROR");
    let (headline, _) = only_record(&env);
    assert!(headline.starts_with("table: 0x"), "{headline}");
}

#[test]
fn the_record_names_the_type_of_a_hidden_error_value() {
    let env = env_with_messages();
    env.exec("securecallfunction(error, {})").unwrap();
    assert_eq!(only_message(&env), "UNKNOWN ERROR");
    let (headline, _) = only_record(&env);
    assert_eq!(headline, "script error (table)");
}

/// VERIFIED (clean-room answer 410): the first local of the raising function gives the name, not
/// the first argument of the protected call.
#[test]
fn the_raising_function_names_the_object_of_a_star_source() {
    let env = env_with_messages();
    env.exec(
        r#"
        local raising = CreateFrame("Frame", "RaisingFrame")
        local other = CreateFrame("Frame", "OtherFrame")
        local chunk = loadstring("local self = ...; MissingFunction()", "*:OnBanana")
        other:SetScript("OnHide", function() chunk(raising) end)
        other:Hide()
        "#,
    )
    .unwrap();
    let message = only_message(&env);
    assert!(
        message.starts_with("[string \"RaisingFrame:OnBanana\"]:1: "),
        "{message}"
    );
}
