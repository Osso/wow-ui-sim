//! Host-owned elapsed-time watchdogs for tainted addon execution.

use std::time::{Duration, Instant};

use super::SimState;
use super::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::{DEFAULT_WATCHDOG_DISPATCH_INTERVAL, LuaState};

// INFERRED (R88bn): timer units are milliseconds and the phase mapping is simulator policy.
const LONG_WATCHDOG_TIMEOUT_MS: u64 = 19_000;
const RUNTIME_WATCHDOG_TIMEOUT_MS: u64 = 200;

/// The limit in force: long in the startup phase and while an addon loads.
pub(crate) fn watchdog_timeout(state: &LuaState) -> LuaResult<Duration> {
    let sim = borrow_state(state)?;
    // VERIFIED (answers 183 and 190, Retail and Mists; INFERRED on the other clients): a
    // positive load depth forces the long limit, and the depth of a load ends before its
    // `ADDON_LOADED`. The depth is the loading stack less its finished entries: a nested load
    // adds to it, and each load guard removes its own entry, also after a Lua error in a file.
    let loading = sim.loading_addon_stack.len() > sim.finished_addon_loads;
    Ok(limit(&sim, sim.startup_script_watchdog_phase || loading))
}

fn limit(sim: &SimState, long: bool) -> Duration {
    let timeout_ms = if long {
        LONG_WATCHDOG_TIMEOUT_MS
    } else {
        RUNTIME_WATCHDOG_TIMEOUT_MS
    };
    sim.script_watchdog_timeout_override
        .unwrap_or(Duration::from_millis(timeout_ms))
}

/// Run a runtime addon load under the long limit, so that a running handler does not time the
/// files that have no scope of their own. The clock of that handler does not stop: after the
/// load, its earlier limit applies to its whole time, the load included (answer 190).
pub(crate) fn with_load_watchdog<T>(
    state: &mut LuaState,
    operation: impl FnOnce(&mut LuaState) -> T,
) -> LuaResult<T> {
    let timeout = limit(&*borrow_state(state)?, true);
    state.with_execution_watchdog(timeout, DEFAULT_WATCHDOG_DISPATCH_INTERVAL, |state| {
        Ok(operation(state))
    })
}

pub(crate) fn with_addon_watchdog<T>(
    state: &mut LuaState,
    owner: &str,
    timeout: Duration,
    restricted: bool,
    operation: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    with_addon_execution_limits(state, owner, timeout, restricted, operation)
}

/// Run the lines of a macro under a time limit. The VM polls a watchdog only in an owner scope,
/// and the secure code of a macro has no addon owner.
pub(crate) fn with_macro_watchdog<T>(
    state: &mut LuaState,
    timeout: Duration,
    operation: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    state.with_instruction_owner("macro", |state| {
        state.with_execution_watchdog(timeout, DEFAULT_WATCHDOG_DISPATCH_INTERVAL, operation)
    })
}

fn with_addon_execution_limits<T>(
    state: &mut LuaState,
    owner: &str,
    timeout: Duration,
    restricted: bool,
    operation: impl FnOnce(&mut LuaState) -> LuaResult<T>,
) -> LuaResult<T> {
    let throttle = restricted_bucket_limits(state, restricted)?;
    state.with_instruction_owner(owner, |state| {
        let execute = |state: &mut LuaState| {
            state.with_execution_watchdog(timeout, DEFAULT_WATCHDOG_DISPATCH_INTERVAL, operation)
        };
        match throttle {
            Some((rate, burst)) => state.with_script_bucket_throttle(
                owner,
                rate,
                burst,
                DEFAULT_WATCHDOG_DISPATCH_INTERVAL,
                execute,
            ),
            None => execute(state),
        }
    })
}

fn restricted_bucket_limits(state: &LuaState, restricted: bool) -> LuaResult<Option<(u64, u64)>> {
    if !restricted {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    if sim.startup_script_watchdog_phase {
        return Ok(None);
    }
    if !sim.cvars.get_bool("luaScriptBucketThrottleEnabled") {
        return Ok(None);
    }
    let rate = parse_bucket_limit(
        &sim.cvars,
        "luaScriptBucketThrottleMaxMsPerSecondRestricted",
    )?;
    let burst = parse_bucket_limit(&sim.cvars, "luaScriptBucketThrottleMaxMsBurstRestricted")?;
    Ok(Some((rate, burst)))
}

fn parse_bucket_limit(cvars: &crate::cvars::CVarStorage, name: &str) -> LuaResult<u64> {
    cvars
        .get(name)
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| rilua::runtime_error(format!("{name}: invalid script bucket limit")))
}

/// The time limits of the addon that owns a frame. The frame identity of the host selects the
/// owner, not the taint, which Lua can edit.
pub(crate) struct FrameLimits<'a> {
    owner: String,
    timeout: Duration,
    frame_id: u64,
    event: Option<&'a str>,
}

impl<'a> FrameLimits<'a> {
    /// `None` for a frame without an addon owner.
    pub(crate) fn of(
        state: &LuaState,
        frame_id: u64,
        event: Option<&'a str>,
    ) -> LuaResult<Option<Self>> {
        let Some(owner) = frame_addon_owner(state, frame_id)? else {
            return Ok(None);
        };
        Ok(Some(Self {
            owner,
            timeout: watchdog_timeout(state)?,
            frame_id,
            event,
        }))
    }

    /// Run a script of the frame. After an error the failed frames are still on the stack.
    pub(crate) fn run(
        &self,
        state: &mut LuaState,
        script: impl FnOnce(&mut LuaState) -> LuaResult<()>,
    ) -> LuaResult<()> {
        let started = Instant::now();
        let result = with_addon_execution_limits(state, &self.owner, self.timeout, true, script);
        if result.is_err() && super::handler_timing::is_enabled() {
            eprintln!(
                "{}",
                format_handler_watchdog_error(
                    &self.owner,
                    self.frame_id,
                    self.event,
                    self.timeout,
                    started.elapsed(),
                )
            );
        }
        result
    }

    /// Run the error report of the script under a new time limit, outside the script bucket.
    pub(crate) fn run_report(&self, state: &mut LuaState, report: impl FnOnce(&mut LuaState)) {
        let result = with_addon_watchdog(state, &self.owner, self.timeout, false, |state| {
            report(state);
            Ok(())
        });
        if let Err(error) = result {
            eprintln!("[handler-report-error] owner={:?} {error}", self.owner);
        }
    }
}

fn format_handler_watchdog_error(
    owner: &str,
    frame_id: u64,
    event: Option<&str>,
    timeout: Duration,
    elapsed: Duration,
) -> String {
    let mut line = format!("[handler-budget-error] owner={owner:?} frame=#{frame_id}");
    if let Some(event) = event {
        line.push_str(&format!(" event={event:?}"));
    }
    line.push_str(&format_watchdog_fields(timeout, elapsed));
    line
}

pub(crate) fn format_file_watchdog_error(
    owner: &str,
    chunk_name: &str,
    timeout: Duration,
    elapsed: Duration,
) -> String {
    format!(
        "[file-budget-error] owner={owner:?} file={chunk_name:?}{}",
        format_watchdog_fields(timeout, elapsed),
    )
}

pub(crate) fn format_file_watchdog_success(
    owner: &str,
    chunk_name: &str,
    timeout: Duration,
    elapsed: Duration,
) -> String {
    format!(
        "[file-budget-success] owner={owner:?} file={chunk_name:?}{}",
        format_watchdog_fields(timeout, elapsed),
    )
}

fn format_watchdog_fields(timeout: Duration, elapsed: Duration) -> String {
    format!(
        " timeout_ms={} elapsed_ms={}",
        timeout.as_millis(),
        elapsed.as_millis(),
    )
}

fn frame_addon_owner(state: &LuaState, frame_id: u64) -> LuaResult<Option<String>> {
    let sim = borrow_state(state)?;
    let addon = sim
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.owner_addon)
        .and_then(|index| sim.addons.get(index as usize));
    Ok(addon
        .filter(|addon| {
            addon.folder_name != "__BuiltIn"
                && !crate::blizzard_ui_sync::is_builtin_addon_folder(&addon.folder_name)
        })
        .map(|addon| addon.folder_name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handler_watchdog_error_reports_owner_event_and_elapsed_time() {
        assert_eq!(
            format_handler_watchdog_error(
                "DynamicAnchors",
                42,
                Some("PLAYER_LOGIN"),
                Duration::from_millis(200),
                Duration::from_millis(219),
            ),
            "[handler-budget-error] owner=\"DynamicAnchors\" frame=#42 event=\"PLAYER_LOGIN\" timeout_ms=200 elapsed_ms=219"
        );
    }

    #[test]
    fn file_watchdog_success_escapes_owner_and_chunk() {
        assert_eq!(
            format_file_watchdog_success(
                "Example\"\n",
                "@Interface/AddOns/Example/Group\"Tools\n.lua",
                Duration::from_millis(19_000),
                Duration::from_millis(27),
            ),
            "[file-budget-success] owner=\"Example\\\"\\n\" file=\"@Interface/AddOns/Example/Group\\\"Tools\\n.lua\" timeout_ms=19000 elapsed_ms=27"
        );
    }
}
