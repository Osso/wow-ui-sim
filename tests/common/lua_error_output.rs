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

use serde_json::Value;

/// Assert that a `lua-errors` run exited with 0 and reported nothing.
///
/// `context` names the flow in the panic message.
pub fn assert_no_lua_errors(context: &str, output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let code = output.status.code();
    let accepted = reports_nothing(code, &stdout, &stderr);
    let exec_failed = stdout.contains("[exec-lua] error") || stderr.contains("[exec-lua] error");

    assert!(
        accepted && !exec_failed,
        "{context} flow emitted Lua errors\n\
         exit code: {code:?}\n\
         stdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// Assert that a `lua-errors` run on Mists reported `stock_error` of the vendor files
/// and nothing else. `stock_error` is the full first line of the
/// message: file, line and text. The error window reports the same line again as "Lua Error: ".
pub fn assert_only_mists_stock_error(context: &str, output: &Output, stock_error: &str) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let entries = printed_entries(&stdout).unwrap_or_default();
    let entries = entries.as_array().cloned().unwrap_or_default();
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
