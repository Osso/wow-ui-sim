use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "../common/bounded_process.rs"]
mod bounded_process;
// The integration tests use the other helpers of this file.
#[allow(dead_code)]
#[path = "../common/lua_error_output.rs"]
mod lua_error_output;

const ADDON: &str = "RunTestsOutputFixture";
const FILE: &str = "failure_output.lua";
const LOADING_FAILURE: &str = "RunTestsOutputFixture: Lua errors during addon loading";
const CLEAN_LOAD_FILE: (&str, &str) = ("main.lua", "RunTestsFixtureValue = 42");
const PASSING_TEST: &str = "test('passing sync', function() assertEquals(42, 6 * 7) end)";
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const PARTY_TAINT_FIXTURE: &str = r#"
test('party changes', function()
    assertTrue(C_AddOns.IsAddOnLoaded('Blizzard_UnitFrame'))
    assertNotNil(CompactRaidFrameContainer)
    assertFalse(issecure())
    local hits, tainted = 0, false
    local function observe()
        hits = hits + 1
        local taint = debug.getstacktaint()
        if not issecure() or taint ~= nil then tainted = true end
    end
    debug.setobjecttaint(observe, nil)
    hooksecurefunc(CompactRaidFrameContainer, 'TryUpdate', observe)
    A_Admin.SetManualClock(100)
    A_Admin.SetPartySize(0)
    A_Admin.SetPartySize(1)
    A_Admin.SetPartyMember(1, 'I13Member', 1, 80)
    assertTrue(hits > 0, 'loaded Blizzard roster handler was not reached')
    assertFalse(tainted, 'loaded Blizzard roster handler inherited taint')
    assertEquals('I13Member', UnitName('party1'))
end)
"#;

fn run_fixture(source: &str) -> Output {
    run_fixture_with_load_files(source, CLEAN_LOAD_FILE, None)
}

fn run_fixture_with_load_files(
    source: &str,
    load_file: (&str, &str),
    other_lua: Option<&str>,
) -> Output {
    let root = tempfile::tempdir().expect("create run-tests fixture");
    std::fs::create_dir(root.path().join("wtf")).unwrap();
    let addons = root.path().join("AddOns");
    let tests = write_load_fixture(&addons, ADDON, load_file).join("tests");
    std::fs::create_dir_all(&tests).expect("create fixture tests directory");
    std::fs::write(tests.join(FILE), source).expect("write fixture tests");
    if let Some(lua) = other_lua {
        write_load_fixture(&addons, "RunTestsOutputFixtureNeighbor", ("main.lua", lua));
    }
    let data = root.path().join("data");
    bounded_process::output(
        90,
        Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(data.join("wow-sim"))
            .args(["--no-saved-vars", "--addons-path"])
            .arg(addons)
            .args(["run-tests", ADDON])
            .env_remove("WOW_SIM_NO_ADDONS")
            .env("XDG_DATA_HOME", data)
            .env("XDG_CONFIG_HOME", root.path().join("config"))
            .env("WOW_SIM_WTF_PATH", root.path().join("wtf")),
    )
    .expect("run bounded real run-tests command")
}

fn write_load_fixture(addons: &Path, name: &str, (file, source): (&str, &str)) -> PathBuf {
    let addon = addons.join(name);
    let lua = addon.join(file);
    std::fs::create_dir_all(lua.parent().unwrap()).expect("create fixture Lua directory");
    std::fs::write(
        addon.join(format!("{name}.toc")),
        format!(
            "## Interface: {}\n{file}\n",
            wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION
        ),
    )
    .expect("write fixture TOC");
    std::fs::write(lua, source).expect("write fixture loading Lua");
    addon
}

/// Prints one line: the bundled addons ran and are usable, the old addon did not
/// run, and no addon tainted a global that Blizzard code reads.
const BUNDLED_ADDONS_PROBE: &str = r#"
print('BUNDLED', C_AddOns.IsAddOnLoaded('Admin'), C_AddOns.IsAddOnLoaded('SimCommands'),
    SlashCmdList.ADMIN ~= nil, SimCommands ~= nil and SimCommands:IsShown(),
    C_AddOns.IsAddOnLoaded('OutOfDateFixture'), OutOfDateFixtureRan,
    (issecurevariable('SlashCmdList')))
"#;

fn write_out_of_date_addon(addons: &Path) {
    let addon = addons.join("OutOfDateFixture");
    std::fs::create_dir_all(&addon).expect("create out-of-date addon");
    let toc = "## Interface: 10000\nOutOfDateFixture.lua\n";
    std::fs::write(addon.join("OutOfDateFixture.toc"), toc).expect("write fixture TOC");
    std::fs::write(
        addon.join("OutOfDateFixture.lua"),
        "OutOfDateFixtureRan = true",
    )
    .expect("write fixture Lua");
}

/// `run-tests` force-loads its target, so this starts through `lua-errors`.
fn default_start(third_party: &Path, data: &Path) -> Output {
    let bundled = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Interface/AddOns");
    bounded_process::output(
        90,
        Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(data.join("wow-sim"))
            .args(["--no-saved-vars", "--addons-path", bundled, "--addons-path"])
            .arg(third_party)
            .args(["--exec-lua", BUNDLED_ADDONS_PROBE, "lua-errors"])
            .env("XDG_DATA_HOME", data)
            .env("WOW_SIM_WTF_PATH", data.join("wtf"))
            .env_remove("WOW_SIM_LOAD_OUT_OF_DATE_ADDONS")
            .env_remove("WOW_SIM_NO_ADDONS"),
    )
    .expect("run bounded default start")
}

#[test]
fn default_start_loads_bundled_addons_and_refuses_out_of_date_addon() {
    let root = tempfile::tempdir().expect("create bundled addons fixture");
    let third_party = root.path().join("AddOns");
    write_out_of_date_addon(&third_party);
    let data = root.path().join("data");
    std::fs::create_dir_all(data.join("wtf")).unwrap();
    let output = default_start(&third_party, &data);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("BUNDLED\ttrue\ttrue\ttrue\ttrue\tfalse\tnil\ttrue\n"),
        "{stdout}"
    );
    lua_error_output::assert_no_lua_errors("default start", &output);
}

#[test]
fn delay_dispatches_addon_timer_and_updates_before_exec_lua() {
    let root = tempfile::tempdir().expect("create delay fixture");
    std::fs::create_dir(root.path().join("wtf")).unwrap();
    let addons = root.path().join("AddOns");
    let addon = addons.join("DelayFixture");
    std::fs::create_dir_all(&addon).expect("create fixture addon");
    std::fs::write(
        addon.join("DelayFixture.toc"),
        format!(
            "## Interface: {}\nDelayFixture.lua\n",
            wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION
        ),
    )
    .expect("write fixture TOC");
    std::fs::write(
        addon.join("DelayFixture.lua"),
        r#"
        DelayFixtureElapsed = 0
        DelayFixtureFired = false
        DelayFixtureScheduled = false
        -- Headless startup dispatches six updates after FIRST_FRAME_RENDERED.
        -- Schedule only on a subsequent update, never during startup.
        local ticks = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("FIRST_FRAME_RENDERED")
        frame:SetScript("OnEvent", function()
            frame:SetScript("OnUpdate", function(_, elapsed)
                ticks = ticks + 1
                if ticks <= 6 then return end
                DelayFixtureElapsed = DelayFixtureElapsed + elapsed
                if not DelayFixtureScheduled then
                    DelayFixtureScheduled = true
                    C_Timer.After(0.5, function() DelayFixtureFired = true end)
                end
            end)
        end)
    "#,
    )
    .expect("write fixture Lua");

    for (delay, scheduled, fired) in [
        (Some(1500), "true", "true"),
        (Some(20), "true", "false"),
        (Some(0), "false", "false"),
        (None, "false", "false"),
    ] {
        let data = root.path().join(format!("data-{delay:?}"));
        let mut command = Command::new(env!("CARGO_BIN_EXE_wow-sim"));
        command
            .args(["--no-saved-vars", "--addons-path"])
            .arg(&addons)
            .arg("--session-wtf-path")
            .arg(data.join("wow-sim"));
        if let Some(delay) = delay {
            command.args(["--delay", &delay.to_string()]);
        }
        let output = bounded_process::output(
            90,
            command
                .args([
                    "--exec-lua",
                    "print('DELAY_RESULT', tostring(DelayFixtureScheduled), tostring(DelayFixtureFired), DelayFixtureElapsed)",
                    "dump-tree",
                    "--filter",
                    "UIParent",
                ])
                .env("XDG_DATA_HOME", data)
                .env("WOW_SIM_WTF_PATH", root.path().join("wtf")),
        )
        .expect("run dump-tree fixture");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let text = format!("{stdout}\n{stderr}");
        assert!(output.status.success(), "dump-tree failed: {text}");
        let line = text
            .lines()
            .find(|line| line.contains("DELAY_RESULT"))
            .unwrap_or_else(|| panic!("missing result: {text}"));
        let values: Vec<_> = line.split_whitespace().collect();
        let index = values
            .iter()
            .position(|value| *value == "DELAY_RESULT")
            .unwrap();
        assert_eq!(values[index + 2], fired, "delay {delay:?}: {line}");
        assert_eq!(values[index + 1], scheduled, "delay {delay:?}: {line}");
        let elapsed: f64 = values[index + 3].parse().expect("numeric elapsed");
        if delay.is_some_and(|delay| delay > 0) {
            assert!(elapsed > 0.0, "delay {delay:?}: {line}");
        }
        println!("delay {delay:?}: {line}");
    }
}

fn assert_failure(output: &Output, name: &str, error: &str, summary: &str) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let captured = format!("{stdout}\n{stderr}");
    assert_eq!(output.status.code(), Some(1), "{captured}");
    for required in [FILE, name, error] {
        assert!(
            captured.contains(required),
            "missing {required}: {captured}"
        );
    }
    let plain = stderr
        .replace("\x1b[31m", "")
        .replace("\x1b[32m", "")
        .replace("\x1b[0m", "");
    let failure = format!("  ✗ {FILE} > {name}\n    ");
    assert_eq!(plain.matches(&failure).count(), 1, "{captured}");
    let (_, details) = plain.split_once(&failure).unwrap();
    let diagnostic = details.lines().next().unwrap();
    assert!(diagnostic.ends_with(error), "{captured}");
    assert!(!plain.contains(LOADING_FAILURE), "{captured}");
    assert!(plain.contains(summary), "{captured}");
    assert!(
        plain.find(&failure).unwrap() < plain.find(summary).unwrap(),
        "{captured}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn party_changes_from_addon_test_do_not_taint_blizzard_handlers() {
    let output = run_fixture(PARTY_TAINT_FIXTURE);
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
    assert!(!text.contains("execution tainted by '"), "{text}");
}

#[test]
fn sync_failure_reaches_process_output() {
    let output = run_fixture(
        "test('passing sync', function() assertEquals(42, 6 * 7) end)\n\
         test('failing sync', function() assertEquals(1, 0) end)",
    );
    assert_failure(
        &output,
        "failing sync",
        "expected 1, got 0",
        "2 tests, 1 passed, 1 failed",
    );
}

#[test]
fn async_failure_reaches_process_output() {
    let output = run_fixture(
        "async_test('passing async', function(done) done() end)\n\
         async_test('failing async', function(done)\n\
             C_Timer.After(0, function()\n\
                 done(function() error('async failure detail', 0) end)\n\
             end)\n\
         end)",
    );
    assert_failure(
        &output,
        "failing async",
        "async failure detail",
        "2 tests, 1 passed, 1 failed",
    );
}

#[test]
fn sync_failure_after_async_registration_reaches_process_output() {
    let output = run_fixture(
        "async_test('passing async', function(done) done() end)\n\
         test('failing mixed sync', function() error('mixed sync failure detail', 0) end)",
    );
    assert_failure(
        &output,
        "failing mixed sync",
        "mixed sync failure detail",
        "2 tests, 1 passed, 1 failed",
    );
}

#[test]
fn passing_tests_keep_success_summary_and_exit_code() {
    let output = run_fixture(
        "test('passing sync', function() assertEquals(42, RunTestsFixtureValue) end)\n\
         async_test('passing async', function(done) done() end)",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(!stderr.contains(LOADING_FAILURE), "{stderr}");
    assert!(
        stderr.contains(&format!("  \x1b[32m✓\x1b[0m {FILE} (2 tests)")),
        "{stderr}"
    );
    assert!(
        stderr.contains("2 tests, \x1b[32m2 passed\x1b[0m, \x1b[31m0 failed\x1b[0m"),
        "{stderr}"
    );
}

#[test]
fn target_addon_load_errors_fail_even_with_passing_tests() {
    for file in ["main.lua", "libs/fixture.lua"] {
        let output = run_fixture_with_load_files(
            PASSING_TEST,
            (file, "error('target fixture load error')"),
            None,
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{file}: {stderr}");
        assert!(stderr.contains("target fixture load error"), "{stderr}");
        assert!(stderr.contains("1 passed"), "{stderr}");
        assert!(stderr.contains("0 failed"), "{stderr}");
        assert!(stderr.contains(LOADING_FAILURE), "{stderr}");
    }
}

#[test]
fn unrelated_addon_load_error_is_printed_without_failing_tests() {
    let output = run_fixture_with_load_files(
        "test('target loaded', function() assertEquals(42, RunTestsFixtureValue) end)",
        CLEAN_LOAD_FILE,
        Some("error('unrelated fixture load error')"),
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("unrelated fixture load error"), "{stderr}");
    assert!(stderr.contains("1 passed"), "{stderr}");
    assert!(!stderr.contains(LOADING_FAILURE), "{stderr}");
}
