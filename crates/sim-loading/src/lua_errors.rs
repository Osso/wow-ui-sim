//! `lua-errors` subcommand: load UI, collect Lua errors, output unique errors as JSON.

use crate::c_api::helpers::global_val;
use crate::lua_api::SimState;
use crate::lua_api::methods::call_function_state;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_errors::extract_error_message;
use sim_base::lua_errors::normalize_error_headline;
use std::collections::BTreeMap;
use std::io::Write;

pub const ERRORS_BY_ADDON_ENV: &str = "WOW_SIM_LUA_ERRORS_BY_ADDON";

/// A unique Lua error or warning with its occurrence count.
#[derive(serde::Serialize)]
pub struct LuaError {
    pub message: String,
    pub count: usize,
    /// The client shows this one as a warning (`LUA_WARNING`), not as an error.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub warning: bool,
}

pub struct UniqueLuaError {
    pub key: String,
    pub message: String,
}

/// The arguments as `tostring` gives them, with tabs between them.
pub fn write_line(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn final_error_summary_lines(state: &SimState, errors: &[LuaError]) -> Vec<String> {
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

pub fn errors_by_addon_lines(state: &SimState) -> Vec<String> {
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
pub fn print_rehash_stats() {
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
pub fn print_rehash_stats() {}

#[cfg(feature = "intern-stats")]
pub fn print_intern_stats() {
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
pub fn print_intern_stats() {}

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

pub fn suppressed_error_summary_lines(state: &SimState) -> Vec<String> {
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

pub fn print_suppressed_error_summary(state: &SimState) {
    for line in suppressed_error_summary_lines(state) {
        eprintln!("{line}");
    }
}

pub fn unique_error_messages(state: &SimState) -> Vec<UniqueLuaError> {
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

/// Format an error for human/JSON display. Preserves the `<source>:<line>:`
/// location so the reader can find the exact call site — distinct from
/// `extract_error_message` which strips it for stable dedup keys.
pub fn format_error_for_display(raw: &str) -> String {
    let mut lines = raw.lines();
    let first_line = lines.next().unwrap_or(raw);
    let mut formatted = normalize_error_headline(first_line, /*strip_location=*/ false);
    for line in lines {
        formatted.push('\n');
        formatted.push_str(line);
    }
    formatted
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
pub fn suppress_stderr() -> Option<i32> {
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
pub fn restore_stderr(saved: Option<i32>) {
    if let Some(fd) = saved {
        unsafe {
            libc::dup2(fd, 2);
            libc::close(fd);
        }
    }
}
