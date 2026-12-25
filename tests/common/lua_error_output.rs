//! Shared assertion for `wow-sim ... lua-errors` output.
//!
//! `src/lua_errors.rs::run_lua_errors` prints the unique-error JSON array to
//! stdout and `final_error_summary_lines` writes the structured summary to
//! stderr:
//!
//! ```text
//! === Final observed Lua error summary ===
//! Status: CLEAN
//! Lua errors: 0 unique, 0 occurrence(s)
//! ```
//!
//! The summary line contains the substring "Lua error", so a plain
//! `stderr.contains("Lua error")` check rejects a clean run. Parse the
//! structured fields instead.
//!
//! The stdout substring guards preserve the checks the per-file helpers used
//! before conversion: user output from `--exec-lua` can print before the JSON
//! array, so a clean summary alone does not prove those substrings are absent.

use std::process::Output;

use serde_json::{Value, json};

/// The one entry that a Mists start may report. INFERRED native behavior
/// (`batch-e/STANCE-START.md`): for a character in no form, `StanceBar.numForms` is still nil
/// when the layouts arrive, and the vendor update stops.
pub const MISTS_STANCE_WARNING: &str = "...AddOns/Blizzard_ActionBar/Classic/StanceBarOverrides.lua:14: attempt to compare number with nil";

/// Assert that a `lua-errors` run exited with 0 and reported nothing. On Mists, exit 1 with
/// exactly [`MISTS_STANCE_WARNING`], once, is accepted too.
///
/// `context` names the flow in the panic message.
pub fn assert_no_lua_errors(context: &str, output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let code = output.status.code();
    let accepted = reports_nothing(code, &stdout, &stderr)
        || cfg!(feature = "client-mists") && reports_stance_warning_only(code, &stdout);
    let exec_failed = stdout.contains("[exec-lua] error") || stderr.contains("[exec-lua] error");

    assert!(
        accepted && !exec_failed,
        "{context} flow emitted Lua errors\n\
         exit code: {code:?}\n\
         stdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// Assert that a `lua-errors` run on Mists reported `stock_error` of the vendor files and
/// [`MISTS_STANCE_WARNING`], and nothing else. `stock_error` is the full first line of the
/// message: file, line and text. The error window reports the same line again as "Lua Error: ".
pub fn assert_only_mists_stock_error(context: &str, output: &Output, stock_error: &str) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let entries = printed_entries(&stdout).unwrap_or_default();
    let entries = without_stock_entry(entries.as_array().cloned().unwrap_or_default());
    let only_stock = !entries.is_empty()
        && entries.iter().all(|entry| {
            let message = entry["message"].as_str().unwrap_or_default();
            let first_line = message.lines().next().unwrap_or_default();
            first_line.strip_prefix("Lua Error: ").unwrap_or(first_line) == stock_error
        });
    let exec_failed = stdout.contains("[exec-lua] error") || stderr.contains("[exec-lua] error");

    assert!(
        only_stock && !exec_failed,
        "{context} flow must report only {stock_error}\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// Remove the stock entry of a start from the entries of a fixture run. On Mists,
/// [`MISTS_STANCE_WARNING`] must be there exactly once; other clients have no stock entry.
pub fn without_stock_entry(mut entries: Vec<Value>) -> Vec<Value> {
    if cfg!(feature = "client-mists") {
        let total = entries.len();
        entries.retain(|entry| *entry != stance_warning());
        assert_eq!(total - entries.len(), 1, "stock entry: {entries:?}");
    }
    entries
}

fn stance_warning() -> Value {
    json!({ "message": MISTS_STANCE_WARNING, "count": 1, "warning": true })
}

fn reports_nothing(code: Option<i32>, stdout: &str, stderr: &str) -> bool {
    let unique = summary_field(stderr, "Lua errors: ")
        .and_then(|value| value.split_whitespace().next())
        .and_then(|count| count.parse::<usize>().ok());
    code == Some(0)
        && summary_field(stderr, "Status: ") == Some("CLEAN")
        && unique == Some(0)
        && stdout.trim_end().ends_with("[]")
        && !stdout.contains("Lua error")
}

fn reports_stance_warning_only(code: Option<i32>, stdout: &str) -> bool {
    code == Some(1) && printed_entries(stdout) == Some(json!([stance_warning()]))
}

/// The JSON array that `lua-errors` prints last; `--exec-lua` output can precede it.
fn printed_entries(stdout: &str) -> Option<Value> {
    let start = if stdout.starts_with('[') {
        0
    } else {
        stdout.rfind("\n[")? + 1
    };
    serde_json::from_str(&stdout[start..]).ok()
}

/// Assert that a run reported no Lua errors for subcommands that print no
/// summary banner (`dump-tree`, `screenshot`, `run-tests`).
///
/// Those commands report errors through the canonical error sink
/// (`Lua error: ...` on stderr) and through `Lua error suppressed ...` lines
/// printed when the environment is dropped. There is no `Status:` line to
/// parse, so judge the error text itself.
pub fn assert_no_lua_sink_errors(context: &str, stdout: &str, stderr: &str) {
    let clean = !stdout.contains("Lua error")
        && !stdout.contains("[exec-lua] error")
        && !stderr.contains("Lua error")
        && !stderr.contains("[exec-lua] error");

    assert!(
        clean,
        "{context} flow emitted Lua errors\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

fn summary_field<'a>(stderr: &'a str, prefix: &str) -> Option<&'a str> {
    stderr
        .lines()
        .find_map(|line| line.strip_prefix(prefix))
        .map(str::trim)
}
