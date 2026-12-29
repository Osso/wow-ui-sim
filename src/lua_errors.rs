//! `lua-errors` subcommand: load UI, collect Lua errors, output unique errors as JSON.

use crate::c_api::helpers::global_val;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::script_helpers::{call_error_handler, collect_lua_error};
use crate::lua_api::{SimState, WowLuaEnv};
use crate::lua_bridge::stack_val;
use crate::screen::ScreenKind;
use crate::startup::{collect_lua_error_startup, run_lua_error_update_ticks};
use rilua::vm::state::LuaState;
use rilua::{LuaApi, LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::BTreeMap;
use std::io::Write;

const ERRORS_BY_ADDON_ENV: &str = "WOW_SIM_LUA_ERRORS_BY_ADDON";

fn char_prefix(value: &str, max: usize) -> &str {
    let mut end = max.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

fn char_suffix(value: &str, max: usize) -> &str {
    let mut start = value.len().saturating_sub(max);
    while !value.is_char_boundary(start) {
        start += 1;
    }
    &value[start..]
}

/// Format a source name using the client's chunkid buffer rules.
pub(crate) fn wow_chunkid(source: &str, bufflen: usize) -> String {
    if let Some(rest) = source.strip_prefix('=') {
        return rest.chars().take(bufflen.saturating_sub(1)).collect();
    }
    if let Some(rest) = source.strip_prefix('@') {
        let max = bufflen.saturating_sub(8);
        if rest.len() > max {
            return format!("...{}", char_suffix(rest, max));
        }
        return rest.to_string();
    }
    let first = source.split(['\r', '\n']).next().unwrap_or(source);
    let max = bufflen.saturating_sub(17);
    if first.len() > max {
        return format!("[string \"{}...\"]", char_prefix(first, max));
    }
    format!("[string \"{first}\"]")
}

/// Format a compile error with the client's syntax buffer width.
pub(crate) fn format_lua_error(error: rilua::LuaError) -> String {
    match error {
        rilua::LuaError::Syntax(syntax) if syntax.raw_message.is_none() => format!(
            "{}:{}: {}",
            wow_chunkid(&syntax.source, 80),
            syntax.line,
            syntax.message
        ),
        other => other.to_string(),
    }
}

/// Correct rilua's long string-source truncation to the client's buffer size.
pub(crate) fn normalize_short_chunk_ids(message: &str) -> String {
    let marker = "[string \"";
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(start) = rest.find(marker) {
        out.push_str(&rest[..start]);
        let after = &rest[start + marker.len()..];
        let Some(end) = after.find("\"]") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let content = &after[..end];
        if let Some(prefix) = content.strip_suffix("...") {
            if prefix.len() > 43 {
                out.push_str(marker);
                out.push_str(char_prefix(prefix, 43));
                out.push_str("...\"]");
                rest = &after[end + 2..];
                continue;
            }
        }
        out.push_str(marker);
        out.push_str(content);
        out.push_str("\"]");
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// A unique Lua error or warning with its occurrence count.
#[derive(serde::Serialize)]
struct LuaError {
    message: String,
    count: usize,
    /// The client shows this one as a warning (`LUA_WARNING`), not as an error.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    warning: bool,
}

struct UniqueLuaError {
    key: String,
    message: String,
}

/// Run headless startup, collect Lua errors, and print unique errors as JSON to stdout.
///
/// `saved_stdout` is the original stdout fd (redirected to stderr during loading).
/// We restore it before printing JSON so only JSON goes to stdout.
/// `exec_lua` is optional Lua code to execute after startup events.
pub fn run_lua_errors(
    env: &mut WowLuaEnv,
    saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    saved_stdout: Option<i32>,
    exec_lua: Option<&str>,
    exec_lua_secure: bool,
) -> bool {
    let asked_screen = env.state().borrow().screen_kind;
    // Suppress stderr during startup events (errors are collected in SimState)
    let saved_stderr = suppress_stderr();

    collect_lua_error_startup(env);

    restore_stderr(saved_stderr);
    env.service_headless_reload(saved_vars)
        .expect("lua-errors startup ReloadUI failed");
    // Before `--exec-lua`, which may leave the screen on purpose.
    if let Some(problem) = unseen_screen_problem(env, asked_screen) {
        collect_lua_error(env.rilua().state(), &problem);
    }

    // Restore stdout BEFORE exec-lua so user `print(...)` lands on the
    // real stdout, not the stderr-redirect that startup logging used.
    // The trailing JSON also writes to real stdout — that's intentional;
    // a post-startup probe (`--exec-lua 'print(state)'`) and the error
    // baseline both go to stdout, with the JSON last.
    restore_stdout(saved_stdout);

    if let Some(code) = exec_lua {
        // Blizzard_PrintHandler.lua has replaced the global `print` with one that
        // writes to the chat frame, so the output of the script would vanish.
        // See PLAN.classic.md Phase 6.5 for the investigation.
        print_to_stdout(env, exec_lua_secure).expect("replace `print` for the lua-errors script");
        if let Err(e) = env.exec_maybe_secure(code, exec_lua_secure) {
            call_error_handler(&mut env.rilua_mut(), &format!("[exec-lua] error: {e}"));
        }
        env.service_headless_reload(saved_vars)
            .expect("lua-errors script ReloadUI failed");
        run_lua_error_update_ticks(env);
        env.service_headless_reload(saved_vars)
            .expect("lua-errors timer ReloadUI failed");
    }

    print_rehash_stats();
    print_intern_stats();
    print_errors_by_addon_if_requested(env);

    let errors = collect_unique_errors(env);
    for line in final_error_summary_lines(&env.state().borrow(), &errors) {
        eprintln!("{line}");
    }
    let json = serde_json::to_string_pretty(&errors).expect("JSON serialization failed");
    println!("{json}");
    errors.is_empty()
}

/// Give the environment of the script a `print` that writes to the standard output.
fn print_to_stdout(env: &WowLuaEnv, secure: bool) -> crate::Result<()> {
    LuaApiMut::register_function(&mut *env.rilua_mut(), "print", write_line)?;
    if secure {
        env.exec_rilua_secure("print = GetGlobalEnvironment().print")?;
    }
    Ok(())
}

/// The arguments as `tostring` gives them, with tabs between them.
fn write_line(state: &mut LuaState) -> LuaResult<u32> {
    let count = (state.top - state.base) as i32;
    let tostring = global_val(state, "tostring");
    let mut line = Vec::new();
    for index in 1..=count {
        if index > 1 {
            line.push(b'\t');
        }
        let value = stack_val(state, index);
        let text = call_function_state(state, tostring, &[value])?;
        if let Val::Str(text) = text
            && let Some(text) = state.gc.string_arena.get(text)
        {
            line.extend_from_slice(text.data());
        }
    }
    line.push(b'\n');
    std::io::stdout()
        .write_all(&line)
        .map_err(|error| runtime_error(format!("print: {error}")))?;
    Ok(0)
}

/// Why this run did not test the asked glue screen. `None` when the frame of the screen is visible.
///
/// A hidden screen runs no `OnShow`, so an empty error list would prove nothing.
fn unseen_screen_problem(env: &WowLuaEnv, asked: ScreenKind) -> Option<String> {
    let screen = asked.glue_screen_name()?;
    let frame = asked.glue_frame_expression()?;
    let visible: Option<bool> = env
        .eval(&format!(
            "local frame = {frame} if frame then return frame:IsVisible() end return nil"
        ))
        .expect("read the visibility of the asked glue screen");
    match visible {
        Some(true) => None,
        Some(false) => Some(format!(
            "lua-errors: the asked screen '{screen}' is not visible after startup, so its OnShow code was not tested"
        )),
        None => Some(format!(
            "lua-errors: the {} client has no '{screen}' screen in its loaded UI",
            crate::client_profile::ACTIVE.subdir()
        )),
    }
}

fn final_error_summary_lines(state: &SimState, errors: &[LuaError]) -> Vec<String> {
    let (warnings, hard_errors): (Vec<_>, Vec<_>) = errors.iter().partition(|error| error.warning);
    let occurrences: usize = hard_errors.iter().map(|error| error.count).sum();
    let mut owners: BTreeMap<Option<&str>, usize> = BTreeMap::new();
    for record in &state.lua_error_records {
        *owners.entry(record.addon_name.as_deref()).or_default() += 1;
    }
    let unattributed = owners.remove(&None).unwrap_or_default();
    let status = if errors.is_empty() { "CLEAN" } else { "FAILED" };
    let mut lines = vec![
        String::from("=== Final observed Lua error summary ==="),
        format!("Status: {status}"),
        format!(
            "Lua errors: {} unique, {occurrences} occurrence(s)",
            hard_errors.len()
        ),
        format!("Lua warnings: {} unique", warnings.len()),
        format!("Attributed owners: {}", owners.len()),
    ];
    lines.extend(
        owners.into_iter().filter_map(|(owner, count)| {
            owner.map(|name| format!("  {name}: {count} occurrence(s)"))
        }),
    );
    lines.push(format!(
        "Unattributed Lua errors: {unattributed} occurrence(s)"
    ));
    lines
}

fn print_errors_by_addon_if_requested(env: &WowLuaEnv) {
    if std::env::var_os(ERRORS_BY_ADDON_ENV).is_none() {
        return;
    }

    let state = env.state().borrow();
    for line in errors_by_addon_lines(&state) {
        eprintln!("{line}");
    }
}

fn errors_by_addon_lines(state: &SimState) -> Vec<String> {
    let grouped = grouped_errors_by_addon(state);
    if grouped.is_empty() {
        return Vec::new();
    }

    let mut lines = vec![String::from("[lua-errors] errors by addon:")];
    for (addon_name, messages) in grouped {
        lines.push(format!("  {addon_name}: {} error(s)", messages.len()));
        for message in messages {
            lines.push(format!("    {}", indent_continuation_lines(&message)));
        }
    }
    lines
}

fn indent_continuation_lines(message: &str) -> String {
    message.replace('\n', "\n    ")
}

#[cfg(feature = "rehash-stats")]
fn print_rehash_stats() {
    const TOP_N: usize = 20;
    let s = rilua::vm::rehash_stats::snapshot();
    eprintln!(
        "[rehash-stats] total={} from_empty={} grow={} frame_backed={} nonframe={}",
        s.total, s.from_empty, s.grow, s.frame_backed, s.nonframe
    );
    print_size_histogram("by new hash size (2^i)", &s.by_new_size, "size");
    print_size_histogram(
        "resizes to hash=0, grouped by old hash size",
        &s.to_zero_from,
        "from",
    );
    print_rehash_callsite_top(TOP_N);
    print_rehash_lua_site_top(TOP_N);
}

#[cfg(feature = "rehash-stats")]
fn print_size_histogram(header: &str, buckets: &[u64; 16], entry_prefix: &str) {
    eprintln!("[rehash-stats] {header}:");
    for (i, count) in buckets.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        let size = if i == 0 { 0 } else { 1u32 << i };
        eprintln!("  {entry_prefix} {size:>6}: {count}");
    }
}

#[cfg(feature = "rehash-stats")]
fn print_rehash_callsite_top(limit: usize) {
    eprintln!("[rehash-stats] top_{limit}_rust_callsites:");
    for ((file, line, column), count) in rilua::vm::rehash_stats::snapshot_callsite_top(limit) {
        eprintln!("  {count:>10} x {file}:{line}:{column}");
    }
}

#[cfg(feature = "rehash-stats")]
fn print_rehash_lua_site_top(limit: usize) {
    eprintln!("[rehash-stats] top_{limit}_lua_settable_sites:");
    for ((source, line), count) in rilua::vm::rehash_stats::snapshot_lua_site_top(limit) {
        eprintln!("  {count:>10} x {source}:{line}");
    }
}

#[cfg(not(feature = "rehash-stats"))]
fn print_rehash_stats() {}

#[cfg(feature = "intern-stats")]
fn print_intern_stats() {
    const TOP_N: usize = 40;
    let top = rilua::vm::intern_stats::snapshot_top(TOP_N);
    let total = rilua::vm::intern_stats::total_calls();
    let unique = rilua::vm::intern_stats::unique_strings();
    eprintln!("[intern-stats] total_calls={total} unique_strings={unique} top_{TOP_N}:",);
    for (data, count) in top {
        let preview = String::from_utf8_lossy(&data);
        let shown: String = preview.chars().take(48).collect();
        let suffix = if preview.len() > 48 { "…" } else { "" };
        eprintln!("  {count:>10} x {shown:?}{suffix}");
    }
}

#[cfg(not(feature = "intern-stats"))]
fn print_intern_stats() {}

/// Deduplicate collected Lua errors by their first line. Preserves first-seen order.
fn collect_unique_errors(env: &WowLuaEnv) -> Vec<LuaError> {
    let state = env.state().borrow();
    let errors = unique_error_messages(&state)
        .into_iter()
        .map(|error| LuaError {
            count: state.lua_error_counts.get(&error.key).copied().unwrap_or(0),
            message: error.message,
            warning: false,
        });
    let warnings = state.lua_warnings.iter().map(|(message, count)| LuaError {
        count: *count,
        message: format_error_for_display(message),
        warning: true,
    });
    errors.chain(warnings).collect()
}

pub fn grouped_errors_by_addon(state: &SimState) -> BTreeMap<String, Vec<String>> {
    let mut grouped = BTreeMap::new();

    for record in &state.lua_error_records {
        let addon_name = record
            .addon_name
            .clone()
            .unwrap_or_else(|| "<unknown>".to_string());
        let message = format_error_for_display(&record.message);
        grouped
            .entry(addon_name)
            .or_insert_with(Vec::new)
            .push(message);
    }

    grouped
}

pub(crate) fn suppressed_error_summary_lines(state: &SimState) -> Vec<String> {
    unique_error_messages(state)
        .into_iter()
        .filter_map(|error| {
            let count = state.lua_error_counts.get(&error.key).copied().unwrap_or(0);
            (count > 1).then(|| {
                format!(
                    "Lua error suppressed {} additional times: {}",
                    count - 1,
                    error.message
                )
            })
        })
        .collect()
}

pub(crate) fn print_suppressed_error_summary(state: &SimState) {
    for line in suppressed_error_summary_lines(state) {
        eprintln!("{line}");
    }
}

fn unique_error_messages(state: &SimState) -> Vec<UniqueLuaError> {
    let mut order = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in &state.lua_errors {
        let key = extract_error_message(raw);
        if state.lua_error_counts.contains_key(&key) && seen.insert(key.clone()) {
            order.push(UniqueLuaError {
                message: format_error_for_display(raw),
                key,
            });
        }
    }
    order
}

/// Extract the core error message, stripping "runtime error: " prefix and the
/// `<source>:<line>:` location chunk so similar errors with different paths
/// dedup against the same key.
pub(crate) fn extract_error_message(raw: &str) -> String {
    let first_line = raw.lines().next().unwrap_or(raw);
    normalize_error_headline(first_line, /*strip_location=*/ true)
}

/// Format an error for human/JSON display. Preserves the `<source>:<line>:`
/// location so the reader can find the exact call site — distinct from
/// `extract_error_message` which strips it for stable dedup keys.
fn format_error_for_display(raw: &str) -> String {
    let mut lines = raw.lines();
    let first_line = lines.next().unwrap_or(raw);
    let mut formatted = normalize_error_headline(first_line, /*strip_location=*/ false);
    for line in lines {
        formatted.push('\n');
        formatted.push_str(line);
    }
    formatted
}

fn normalize_error_headline(first_line: &str, strip_location: bool) -> String {
    let stripped = first_line
        .strip_prefix("runtime error: ")
        .unwrap_or(first_line);
    if strip_location {
        strip_lua_location_prefix(stripped)
    } else {
        stripped.to_string()
    }
}

fn strip_lua_location_prefix(msg: &str) -> String {
    let Some((prefix, body)) = msg.rsplit_once(": ") else {
        return msg.to_string();
    };
    let Some((before_line, line)) = prefix.rsplit_once(':') else {
        return msg.to_string();
    };
    if line.parse::<usize>().is_err() {
        return msg.to_string();
    }

    match before_line.rsplit_once(": ") {
        Some((context, _source)) => format!("{context}: {body}"),
        None => body.to_string(),
    }
}

/// Redirect stdout (fd 1) to stderr (fd 2). Returns saved original stdout fd.
pub fn redirect_stdout_to_stderr() -> Option<i32> {
    unsafe {
        let saved = libc::dup(1);
        if saved < 0 {
            return None;
        }
        libc::dup2(2, 1); // stdout now points to stderr
        Some(saved)
    }
}

/// Restore stdout from a saved fd.
pub fn restore_stdout(saved: Option<i32>) {
    if let Some(fd) = saved {
        unsafe {
            libc::dup2(fd, 1);
            libc::close(fd);
        }
    }
}

/// Redirect stderr to /dev/null. Returns saved original stderr fd.
fn suppress_stderr() -> Option<i32> {
    unsafe {
        let saved = libc::dup(2);
        if saved < 0 {
            return None;
        }
        let devnull = libc::open(b"/dev/null\0".as_ptr().cast(), libc::O_WRONLY);
        if devnull < 0 {
            libc::close(saved);
            return None;
        }
        libc::dup2(devnull, 2);
        libc::close(devnull);
        Some(saved)
    }
}

/// Restore stderr from a saved fd.
fn restore_stderr(saved: Option<i32>) {
    if let Some(fd) = saved {
        unsafe {
            libc::dup2(fd, 2);
            libc::close(fd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        collect_unique_errors, errors_by_addon_lines, grouped_errors_by_addon,
        unseen_screen_problem,
    };
    use crate::lua_api::AddonInfo;
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;
    use crate::startup::collect_lua_error_startup;
    use rilua::LuaApi;

    #[test]
    fn collect_unique_errors_preserves_traceback_in_output_message() {
        let env = WowLuaEnv::new().expect("lua env");
        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: repeated boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let errors = collect_unique_errors(&env);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].count, 1);
        assert_eq!(
            errors[0].message,
            "repeated boom\nstack traceback:\n\t[C]: in function 'error'"
        );
    }

    #[test]
    fn collect_lua_error_startup_captures_deferred_on_update_errors() {
        let env = WowLuaEnv::new().expect("lua env");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "LuaErrorsDeferredOnUpdateProbe", UIParent)
            frame:SetScript("OnUpdate", function(self)
                self:SetScript("OnUpdate", function()
                    error("deferred onupdate boom")
                end)
            end)
            "#,
        )
        .expect("install deferred OnUpdate probe");

        collect_lua_error_startup(&env);

        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            errors
                .iter()
                .any(|error| error.contains("deferred onupdate boom")),
            "lua-errors startup collection should run enough OnUpdate ticks to catch deferred handler errors: {errors:?}"
        );
    }

    #[test]
    fn collect_lua_error_startup_shows_the_screen_behind_the_warning() {
        let env = WowLuaEnv::new().expect("lua env");
        env.set_screen_mode(ScreenKind::CharacterCreate);
        env.exec(
            r#"
            CreateFrame("Frame", "CharacterCreateFrame"):Hide()
            CharacterCreateFrame:SetScript("OnShow", function() error("create onshow boom") end)
            CreateFrame("Frame", "PhotosensitivityWarningFrame")
            function PhotosensitivityWarningFrame:GetLockedByOtherWarning() return false end
            function PhotosensitivityWarningFrame:ShowNextFrame()
                self:Hide()
                CharacterCreateFrame:Show()
            end
            "#,
        )
        .expect("install the warning and the screen");
        let problem = unseen_screen_problem(&env, ScreenKind::CharacterCreate).unwrap();
        assert!(problem.contains("'charcreate' is not visible"), "{problem}");

        collect_lua_error_startup(&env);

        assert_eq!(
            unseen_screen_problem(&env, ScreenKind::CharacterCreate),
            None
        );
        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            errors
                .iter()
                .any(|error| error.contains("create onshow boom")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_client_without_the_asked_screen_is_named_plainly() {
        let env = WowLuaEnv::new().expect("lua env");
        env.set_screen_mode(ScreenKind::Login);
        env.exec("AccountLogin = nil").unwrap();
        let problem = unseen_screen_problem(&env, ScreenKind::Login).unwrap();
        assert!(
            problem.contains("client has no 'login' screen"),
            "{problem}"
        );
        assert_eq!(unseen_screen_problem(&env, ScreenKind::Game), None);
    }

    #[test]
    fn grouped_errors_by_addon_preserves_traceback_lines() {
        let env = WowLuaEnv::new().expect("lua env");
        env.register_addon(AddonInfo {
            folder_name: "TestAddon".to_string(),
            title: "TestAddon".to_string(),
            enabled: true,
            loaded: true,
            ..Default::default()
        });
        let loading_index = {
            let state = env.state().borrow();
            state
                .addons
                .iter()
                .position(|addon| addon.folder_name == "TestAddon")
                .expect("TestAddon should be registered") as u16
        };
        env.state().borrow_mut().loading_addon_index = Some(loading_index);

        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: [OnLoad] SomeFrame: Interface/AddOns/TestAddon/Main.lua:9: boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let state = env.state().borrow();
        let grouped = grouped_errors_by_addon(&state);
        // Preserves the source:line prefix so the reader can find the call site —
        // see Phase 6.2 of PLAN.classic.md for the rationale.
        assert_eq!(
            grouped.get("TestAddon"),
            Some(&vec![String::from(
                "[OnLoad] SomeFrame: Interface/AddOns/TestAddon/Main.lua:9: boom\nstack traceback:\n\t[C]: in function 'error'"
            )])
        );
    }

    #[test]
    fn errors_by_addon_lines_include_counts_and_indented_tracebacks() {
        let env = WowLuaEnv::new().expect("lua env");
        env.register_addon(AddonInfo {
            folder_name: "TraceAddon".to_string(),
            title: "TraceAddon".to_string(),
            enabled: true,
            loaded: true,
            ..Default::default()
        });
        let loading_index = {
            let state = env.state().borrow();
            state
                .addons
                .iter()
                .position(|addon| addon.folder_name == "TraceAddon")
                .expect("TraceAddon should be registered") as u16
        };
        env.state().borrow_mut().loading_addon_index = Some(loading_index);

        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: Interface/AddOns/TraceAddon/Main.lua:4: boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let state = env.state().borrow();
        let lines = errors_by_addon_lines(&state);
        assert_eq!(lines[0], "[lua-errors] errors by addon:");
        assert_eq!(lines[1], "  TraceAddon: 1 error(s)");
        assert_eq!(
            lines[2],
            "    Interface/AddOns/TraceAddon/Main.lua:4: boom\n    stack traceback:\n    \t[C]: in function 'error'"
        );
    }
}
