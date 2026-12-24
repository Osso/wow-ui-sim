//! Behavioural tests for the shared `lua-errors` output assertion.

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::os::unix::process::ExitStatusExt;
use std::process::{ExitStatus, Output};

use lua_error_output::{MISTS_STANCE_WARNING, assert_no_lua_errors, assert_no_lua_sink_errors};
use serde_json::{Value, json};

const CLEAN_STDERR: &str = "\
=== Final observed Lua error summary ===
Status: CLEAN
Lua errors: 0 unique, 0 occurrence(s)
Attributed owners: 0
Unattributed Lua errors: 0 occurrence(s)
";

const FAILED_STDERR: &str = "\
=== Final observed Lua error summary ===
Status: FAILED
Lua errors: 1 unique, 1 occurrence(s)
Attributed owners: 1
  Foo: 1 occurrence(s)
Unattributed Lua errors: 0 occurrence(s)
";

fn output(code: i32, stdout: &str, stderr: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: stdout.into(),
        stderr: stderr.into(),
    }
}

fn accepts(output: &Output) -> bool {
    std::panic::catch_unwind(|| assert_no_lua_errors("case", output)).is_ok()
}

fn warning(message: &str, count: usize) -> Value {
    json!({ "message": message, "count": count, "warning": true })
}

fn failed_with(entries: Value) -> Output {
    output(1, &format!("{entries:#}\n"), FAILED_STDERR)
}

#[test]
fn accepts_clean_summary() {
    assert_no_lua_errors("clean", &output(0, "[]", CLEAN_STDERR));
}

#[test]
fn accepts_the_stance_warning_on_mists_only() {
    let run = failed_with(json!([warning(MISTS_STANCE_WARNING, 1)]));
    assert_eq!(accepts(&run), cfg!(feature = "client-mists"));
}

#[test]
fn rejects_the_stance_warning_twice() {
    assert!(!accepts(&failed_with(json!([warning(
        MISTS_STANCE_WARNING,
        2
    )]))));
    let listed_twice = json!([
        warning(MISTS_STANCE_WARNING, 1),
        warning(MISTS_STANCE_WARNING, 1)
    ]);
    assert!(!accepts(&failed_with(listed_twice)));
}

#[test]
fn rejects_another_entry() {
    assert!(!accepts(&failed_with(json!([warning("boom", 1)]))));
    let both = json!([warning(MISTS_STANCE_WARNING, 1), warning("boom", 1)]);
    assert!(!accepts(&failed_with(both)));
}

#[test]
fn rejects_exit_one_without_entries() {
    assert!(!accepts(&output(1, "[]", CLEAN_STDERR)));
}

#[test]
fn rejects_failed_summary_with_exit_zero() {
    assert!(!accepts(&output(0, "[]", FAILED_STDERR)));
}

#[test]
fn rejects_missing_summary() {
    assert!(!accepts(&output(0, "[]", "no summary here\n")));
}

#[test]
fn rejects_exec_lua_error() {
    let stderr = format!("{CLEAN_STDERR}[exec-lua] error: boom\n");
    assert!(!accepts(&output(0, "[]", &stderr)));
    assert!(!accepts(&output(
        0,
        "[exec-lua] error: boom\n[]",
        CLEAN_STDERR
    )));
}

#[test]
fn rejects_lua_error_text_on_stdout() {
    assert!(!accepts(&output(0, "Lua error: boom\n[]", CLEAN_STDERR)));
}

#[test]
fn accepts_sink_output_without_summary() {
    assert_no_lua_sink_errors("sink-clean", "frame tree\n", "[Startup] complete\n");
}

#[test]
fn sink_rejects_lua_error_text() {
    let result = std::panic::catch_unwind(|| {
        assert_no_lua_sink_errors("sink-dirty", "", "Lua error: boom\n")
    });
    assert!(result.is_err(), "sink helper accepted a Lua error line");
}

#[test]
fn sink_rejects_exec_lua_error_text() {
    let result = std::panic::catch_unwind(|| {
        assert_no_lua_sink_errors("sink-exec", "", "[exec-lua] error: boom\n")
    });
    assert!(
        result.is_err(),
        "sink helper accepted an exec-lua error line"
    );
}
