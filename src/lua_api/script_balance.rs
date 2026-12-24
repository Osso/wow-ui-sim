//! The two shared script balances of the client
//! (docs/specs/script-bucket-throttle-limits.md). The VM keeps the balances;
//! this module marks the script call boundaries, supplies the selection and the
//! CVar settings, and delivers the refusal.

use std::time::Duration;

use rilua::vm::state::{LuaState, ScriptBalanceKind, ScriptGate, ScriptRun};
use rilua::{LuaResult, Val};

use super::env::WowLuaAppData;
use super::methods::{borrow_state, table_get, val_to_string};
use super::script_helpers::{call_error_handler_raw_state, call_error_handler_state};
use crate::client_profile::{ACTIVE, ClientProfile};

const REFUSAL_GLOBAL: &str = "ERROR_SCRIPT_EXECUTION_LIMIT";
const REFUSAL_FALLBACK: &str = "Script from \"%s\" has exceeded its execution time limit.";

/// Each balance with its maximum CVar and its refill CVar.
const BALANCE_CVARS: [(ScriptBalanceKind, &str, &str); 2] = [
    (
        ScriptBalanceKind::Normal,
        "luaScriptBucketThrottleMaxMsBurstNormal",
        "luaScriptBucketThrottleMaxMsPerSecondNormal",
    ),
    (
        ScriptBalanceKind::Restricted,
        "luaScriptBucketThrottleMaxMsBurstRestricted",
        "luaScriptBucketThrottleMaxMsPerSecondRestricted",
    ),
];

/// What a dispatch receives for a refused call: the result of a script that
/// returned nothing.
pub(crate) trait NoReturn {
    fn no_return() -> Self;
}

impl NoReturn for () {
    fn no_return() -> Self {}
}

impl NoReturn for Val {
    fn no_return() -> Self {
        Val::Nil
    }
}

impl NoReturn for Vec<Val> {
    fn no_return() -> Self {
        Vec::new()
    }
}

/// Run `operation`, a host call of the script `function`, against the balances.
/// `None`: the client refused the call, and the refusal went to the error handler.
pub(crate) fn run_script<T>(
    state: &mut LuaState,
    function: Val,
    operation: impl FnOnce(&mut LuaState) -> T,
) -> Option<T> {
    let run =
        apply_cvars(state).and_then(|()| state.run_measured_script(function, gate, operation));
    match run {
        Ok(ScriptRun::Completed(value)) => return Some(value),
        Ok(ScriptRun::Refused { source }) => deliver_refusal(state, &source),
        Err(error) => call_error_handler_state(state, &error.to_string()),
    }
    None
}

/// The first `PLAYER_ENTERING_WORLD` dispatch of this UI has returned: fill
/// both balances from the settings and start the debit. A reload makes a new
/// VM, so the debit is off and the balances are full again until then.
pub(crate) fn start_debit(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath || debit_started(state) {
        return Ok(());
    }
    apply_cvars(state)?;
    state.reset_script_balances();
    if let Some(app) = state.app_data::<WowLuaAppData>() {
        app.script_debit_started.set(true);
    }
    Ok(())
}

fn debit_started(state: &LuaState) -> bool {
    state
        .app_data::<WowLuaAppData>()
        .is_some_and(|app| app.script_debit_started.get())
}

fn gate(state: &LuaState) -> LuaResult<ScriptGate> {
    let sim = borrow_state(state)?;
    let balance = if super::execution_budget::long_limit_in_force(&sim) {
        ScriptBalanceKind::Normal
    } else {
        ScriptBalanceKind::Restricted
    };
    let enabled = sim
        .cvars
        .cached_integer_nonzero("luaScriptBucketThrottleEnabled")
        == Some(true);
    Ok(ScriptGate {
        balance,
        debit: enabled && debit_started(state),
    })
}

/// The client ignores a zero setting. A lower maximum clamps the balance.
fn apply_cvars(state: &mut LuaState) -> LuaResult<()> {
    for (kind, max_cvar, refill_cvar) in BALANCE_CVARS {
        if let Some(max) = nonzero_millis(state, max_cvar)? {
            state.set_script_balance_max(kind, max);
        }
        if let Some(refill) = nonzero_millis(state, refill_cvar)? {
            state.set_script_balance_refill(kind, refill);
        }
    }
    Ok(())
}

fn nonzero_millis(state: &LuaState, cvar: &str) -> LuaResult<Option<Duration>> {
    let value = borrow_state(state)?.cvars.get(cvar);
    Ok(value
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|millis| *millis > 0)
        .map(Duration::from_millis))
}

/// The wrapper refusal: one call of the error handler with the formatted message.
fn deliver_refusal(state: &mut LuaState, source: &str) {
    let globals = Val::Table(state.global);
    let localized = table_get(state, globals, REFUSAL_GLOBAL);
    let format = val_to_string(state, localized)
        .filter(|format| !format.is_empty())
        .unwrap_or_else(|| REFUSAL_FALLBACK.to_owned());
    call_error_handler_raw_state(state, &format.replacen("%s", source, 1));
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[path = "script_balance_tests.rs"]
mod tests;
