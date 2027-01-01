use std::path::PathBuf;

pub const MAX_ASYNC_TICKS: u32 = 500;

/// Reset test registry between files (TestFramework globals stay alive).
pub const TEST_RESET: &str = r#"
__addon_tests = {}
__addon_test_results = {}
__async_done = false
__async_error = nil
"#;

/// Run one sync test and store its result; async tests are handled separately.
pub const SYNC_RUNNER: &str = r#"
local t = __addon_tests[idx]
if not t.async then
    local ok, err = pcall(t.fn)
    __addon_test_results[#__addon_test_results + 1] = {
        name = t.name,
        ok = ok,
        err = ok and "" or tostring(err),
    }
end
"#;

/// Start a single async test by index. Sets up __async_done tracking.
/// `idx` is prepended by `run_async_test` as `local idx = <n>` — this chunk has
/// no varargs, so it must use that local rather than `...`.
pub const ASYNC_START: &str = r#"
local t = __addon_tests[idx]
__async_done = false
__async_error = nil
local function done(assertion_fn)
    if assertion_fn then
        local ok, err = pcall(assertion_fn)
        if not ok then
            __async_error = tostring(err)
        end
    end
    __async_done = true
end
local ok, err = pcall(t.fn, done)
if not ok then
    __async_error = tostring(err)
    __async_done = true
end
"#;

pub fn print_summary_and_exit(
    addon_name: &str,
    total_passed: u32,
    total_failed: u32,
    has_load_errors: bool,
) {
    let total = total_passed + total_failed;
    eprintln!(
        "\n{total} tests, \x1b[32m{total_passed} passed\x1b[0m, \x1b[31m{total_failed} failed\x1b[0m"
    );
    if has_load_errors {
        eprintln!("{addon_name}: Lua errors during addon loading");
    }
    if total_failed > 0 || has_load_errors {
        std::process::exit(1);
    }
}

/// Collect .lua files from a tests directory.
pub fn collect_test_files(dir: &PathBuf) -> Result<Vec<PathBuf>, String> {
    let files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed to read {}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "lua"))
        .collect();

    if files.is_empty() {
        return Err(format!("No .lua test files found in {}", dir.display()));
    }
    Ok(files)
}
