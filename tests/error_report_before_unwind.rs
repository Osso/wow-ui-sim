//! The error handler runs while the failed frames are on the stack (clean-room answer 408).

use std::time::Duration;
use wow_ui_sim::lua_api::WowLuaEnv;

const COLLECT_REPORTS: &str = r#"
    Reports = {}
    seterrorhandler(function(message)
        Reports[#Reports + 1] = { message = message, stack = debugstack() }
    end)
    function CheckReport(index, text, failing)
        local report = Reports[index]
        assert(report, "no report " .. index)
        assert(report.message:find(text, 1, true), report.message)
        assert(report.stack:find(failing, 1, true), failing .. " is not in\n" .. report.stack)
        return report
    end
"#;

fn env_with_reports() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(COLLECT_REPORTS).expect("error handler");
    env
}

#[test]
fn the_handler_sees_the_failing_function_of_an_on_show_script() {
    env_with_reports()
        .exec(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            frame:Hide()
            frame:SetScript("OnShow", function()
                local function failing_step() error("show failed") end
                failing_step()
            end)
            frame:Show()
            assert(#Reports == 1, #Reports)
            CheckReport(1, "show failed", "failing_step")
            assert(frame:IsShown(), "the caller of Show continues")
            "#,
        )
        .expect("OnShow report");
}

#[test]
fn the_handler_sees_the_failing_function_of_a_timer_callback() {
    let env = env_with_reports();
    env.exec(
        r#"
        C_Timer.After(0, function()
            local function failing_tick() error("timer failed") end
            failing_tick()
        end)
        C_Timer.After(0, function() LaterTimerRan = true end)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(#Reports == 1, #Reports)
        CheckReport(1, "timer failed", "failing_tick")
        assert(LaterTimerRan)
        "#,
    )
    .expect("timer report");
}

#[test]
fn an_inner_script_error_is_reported_before_the_error_of_the_outer_script() {
    env_with_reports()
        .exec(
            r#"
            local inner = CreateFrame("Frame", nil, UIParent)
            inner:Hide()
            inner:SetScript("OnShow", function()
                local function inner_step() error("inner failed") end
                inner_step()
            end)
            local outer = CreateFrame("Frame", nil, UIParent)
            outer:Hide()
            outer:SetScript("OnShow", function()
                local function outer_step()
                    inner:Show()
                    error("outer failed")
                end
                outer_step()
            end)
            outer:Show()
            assert(#Reports == 2, #Reports)
            CheckReport(1, "inner failed", "inner_step")
            CheckReport(1, "inner failed", "outer_step")
            local second = CheckReport(2, "outer failed", "outer_step")
            assert(not second.stack:find("inner_step", 1, true), second.stack)
            "#,
        )
        .expect("nested reports");
}

#[test]
fn a_failing_error_handler_runs_once_and_the_caller_continues() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        HandlerCalls = 0
        seterrorhandler(function()
            HandlerCalls = HandlerCalls + 1
            error("handler failed")
        end)
        local frame = CreateFrame("Frame", nil, UIParent)
        frame:Hide()
        frame:SetScript("OnShow", function() error("show failed") end)
        frame:Show()
        assert(HandlerCalls == 1, HandlerCalls)
        "#,
    )
    .expect("the caller continues");
    let state = env.state().borrow();
    assert_eq!(state.lua_warnings.len(), 1);
    assert!(state.lua_warnings[0].0.contains("handler failed"));
}

#[test]
fn the_report_of_an_error_value_that_is_no_text_sees_the_failing_function() {
    env_with_reports()
        .exec(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            frame:Hide()
            frame:SetScript("OnShow", function() error({}) end)
            frame:Show()
            CheckReport(1, "UNKNOWN ERROR", "error")
            "#,
        )
        .expect("table error report");
}

fn load_addon_files(env: &WowLuaEnv, files: &[(&str, &str)]) {
    let directory = tempfile::tempdir().unwrap();
    let addon = directory.path().join("ReportLimit");
    std::fs::create_dir_all(&addon).unwrap();
    let mut toc_text = "## Interface: 120000\n".to_string();
    for (name, text) in files {
        toc_text.push_str(&format!("{name}\n"));
        std::fs::write(addon.join(name), text).unwrap();
    }
    let toc = addon.join("ReportLimit.toc");
    std::fs::write(&toc, toc_text).unwrap();
    env.exec("pcall(SetCVar, 'luaScriptBucketThrottleEnabled', '0')")
        .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
}

/// An addon with an `OnEvent` script; only the scripts of addon frames have a time limit.
fn load_event_addon(env: &WowLuaEnv, script: &str) {
    env.set_script_watchdog_timeout_for_tests(Duration::from_secs(60));
    let file = format!(
        "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_LOGIN'); \
         frame:SetScript('OnEvent', function() {script} end)"
    );
    load_addon_files(env, &[("main.lua", &file)]);
}

const FAILING_FILE: &str = "local function failing_step() error('file failed') end failing_step()";

#[test]
fn the_handler_sees_the_failing_function_of_an_addon_file() {
    let env = env_with_reports();
    env.exec(
        r#"
        local collect = geterrorhandler()
        seterrorhandler(function(message)
            HandlerIsSecure = issecure()
            collect(message)
        end)
        "#,
    )
    .unwrap();
    load_addon_files(
        &env,
        &[
            ("broken.lua", FAILING_FILE),
            ("next.lua", "NextFileRan = true"),
        ],
    );
    env.exec(
        r#"
        assert(#Reports == 1, #Reports)
        CheckReport(1, "file failed", "failing_step")
        assert(HandlerIsSecure, "the handler runs under the taint of the caller of the file")
        assert(NextFileRan)
        "#,
    )
    .expect("file report");
}

#[test]
fn the_handler_sees_the_failing_function_of_an_inline_xml_script() {
    let env = env_with_reports();
    let xml =
        format!("<Ui><Script>{FAILING_FILE}</Script><Script>NextScriptRan = true</Script></Ui>");
    load_addon_files(&env, &[("broken.xml", &xml)]);
    env.exec(
        r#"
        assert(#Reports == 1, #Reports)
        CheckReport(1, "file failed", "failing_step")
        assert(NextScriptRan)
        "#,
    )
    .expect("inline script report");
}

/// INFERRED: a file and its error report have the limits of a frame script.
#[test]
fn an_endless_file_and_an_endless_handler_do_not_stop_the_next_file() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        HandlerCalls = 0
        seterrorhandler(function(message)
            HandlerCalls = HandlerCalls + 1
            Stopped = message
            while true do end
        end)
        "#,
    )
    .unwrap();
    env.set_script_watchdog_timeout_for_tests(Duration::from_millis(200));
    load_addon_files(
        &env,
        &[
            ("endless.lua", "while true do end"),
            ("next.lua", "NextFileRan = true"),
        ],
    );
    env.exec(
        r#"
        assert(HandlerCalls == 1, HandlerCalls)
        assert(Stopped:find("script ran too long", 1, true), Stopped)
        assert(NextFileRan)
        "#,
    )
    .expect("the load continues");
}

/// INFERRED: the handler has its own time limit, so a stopped script is still reported.
#[test]
fn a_script_stopped_by_its_time_limit_is_reported_by_a_handler_with_a_new_limit() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        HandlerCalls = 0
        seterrorhandler(function(message)
            HandlerCalls = HandlerCalls + 1
            Stopped = message
            for _ = 1, 30000 do end
            HandlerFinished = true
        end)
        "#,
    )
    .unwrap();
    load_event_addon(&env, "while true do end");
    env.set_script_watchdog_timeout_for_tests(Duration::from_millis(500));
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec(
        r#"
        assert(HandlerCalls == 1, HandlerCalls)
        assert(Stopped:find("script ran too long", 1, true), Stopped)
        assert(HandlerFinished, "the handler ran past the poll interval")
        "#,
    )
    .expect("report of the stopped script");
}

#[test]
fn an_endless_error_handler_is_stopped_and_not_called_again() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        HandlerCalls = 0
        seterrorhandler(function()
            HandlerCalls = HandlerCalls + 1
            while true do end
        end)
        "#,
    )
    .unwrap();
    load_event_addon(&env, "error('event failed')");
    env.set_script_watchdog_timeout_for_tests(Duration::from_millis(50));
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec("assert(HandlerCalls == 1, HandlerCalls)").unwrap();
    let state = env.state().borrow();
    assert!(
        state
            .lua_warnings
            .iter()
            .any(|warning| warning.0.contains("script ran too long"))
    );
}

const COUNT_OVERFLOWS: &str = r#"
    HandlerCalls = 0
    seterrorhandler(function(message)
        HandlerCalls = HandlerCalls + 1
        -- The handler has room for calls of its own.
        local ok, text = pcall(string.upper, message)
        Overflow = ok and text
    end)
    function CheckOneOverflow()
        assert(HandlerCalls == 1, HandlerCalls)
        assert(Overflow and Overflow:find("STACK OVERFLOW", 1, true), tostring(Overflow))
    end
    function Recurse() Recurse() return 1 end
"#;

#[test]
fn endless_recursion_in_on_show_is_reported_once_and_later_scripts_run() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(COUNT_OVERFLOWS).unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", nil, UIParent)
        frame:Hide()
        frame:SetScript("OnShow", function() Recurse() end)
        frame:Show()
        CheckOneOverflow()
        assert(frame:IsShown(), "the caller continues")
        frame:SetScript("OnHide", function() NextScriptRan = true end)
        frame:Hide()
        assert(NextScriptRan and HandlerCalls == 1)
        "#,
    )
    .expect("overflow in OnShow");
}

#[test]
fn endless_recursion_in_a_timer_is_reported_once_and_later_timers_run() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(COUNT_OVERFLOWS).unwrap();
    env.exec(
        r#"
        C_Timer.After(0, function() Recurse() end)
        C_Timer.After(0, function() LaterTimerRan = true end)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("CheckOneOverflow() assert(LaterTimerRan)")
        .expect("overflow in a timer");
}

/// Each level is a host call, so the limit is 200 nested calls and not the Lua frames.
#[test]
fn a_script_that_starts_itself_without_end_is_reported_once() {
    std::thread::Builder::new()
        .stack_size(wow_ui_sim::stack::PROGRAM_STACK_BYTES)
        .spawn(|| {
            let env = WowLuaEnv::new().expect("Lua environment");
            env.exec(COUNT_OVERFLOWS).unwrap();
            env.exec(
                r#"
                local frame = CreateFrame("Frame", nil, UIParent)
                local started, finished = 0, 0
                frame:SetScript("OnAttributeChanged", function(self, name, value)
                    started = started + 1
                    self:SetAttribute(name, value + 1)
                    finished = finished + 1
                end)
                frame:SetAttribute("level", 1)
                CheckOneOverflow()
                assert(started > 150 and started <= 200, started)
                assert(finished == started, "every caller continues")
                frame:SetScript("OnAttributeChanged", function() NextScriptRan = true end)
                frame:SetAttribute("level", 0)
                assert(NextScriptRan and HandlerCalls == 1)
                "#,
            )
            .expect("overflow of nested scripts");
        })
        .unwrap()
        .join()
        .expect("the process survives the overflow");
}
