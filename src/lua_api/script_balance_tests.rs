//! The balances are driven by the script clock of the VM, never by real time.

use std::time::Duration;

use rilua::vm::state::{LuaState, ScriptBalanceKind};
use rilua::{LuaApiMut, LuaResult, Val};

use crate::lua_api::WowLuaEnv;
use crate::lua_bridge::stack_val;

const SETUP: &str = r#"
    Calls, Errors = {}, {}
    seterrorhandler(function(...) Errors[#Errors + 1] = { select('#', ...), ... } end)
    function Script(name, milliseconds, source, event)
        local frame = CreateFrame('Frame')
        local handler = function()
            Calls[#Calls + 1] = name
            AdvanceScriptClock(milliseconds)
        end
        if source then debug.setobjecttaint(handler, source) end
        frame:RegisterEvent(event or 'PLAYER_LOGIN')
        frame:SetScript('OnEvent', handler)
    end
"#;

fn advance_script_clock(state: &mut LuaState) -> LuaResult<u32> {
    if let Val::Num(millis) = stack_val(state, 1) {
        state.advance_script_clock(Duration::from_millis(millis as u64));
    }
    Ok(0)
}

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut lua = env.lua.borrow_mut();
        lua.state_mut().advance_script_clock(Duration::ZERO);
        LuaApiMut::register_function(&mut *lua, "AdvanceScriptClock", advance_script_clock)
            .unwrap();
    }
    env.exec(SETUP).unwrap();
    env
}

fn entered_env() -> WowLuaEnv {
    let env = env();
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    env
}

fn restricted(env: &WowLuaEnv) -> u128 {
    let lua = env.lua.borrow();
    lua.state()
        .script_balance(ScriptBalanceKind::Restricted)
        .as_millis()
}

fn set_restricted(env: &WowLuaEnv, millis: u64) {
    env.lua
        .borrow_mut()
        .state_mut()
        .set_script_balance(ScriptBalanceKind::Restricted, Duration::from_millis(millis));
}

#[test]
fn the_debit_starts_after_the_first_world_entry_returns() {
    let env = env();
    env.exec("Script('entry', 300, 'Probe', 'PLAYER_ENTERING_WORLD')")
        .unwrap();
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    assert_eq!(restricted(&env), 1_000);
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    assert_eq!(restricted(&env), 700);
}

#[test]
fn an_empty_balance_loses_the_insecure_call_and_dispatch_continues() {
    let env = entered_env();
    env.exec(
        "Script('first', 200, 'First') Script('second', 0, 'Second') Script('secure', 0, nil)",
    )
    .unwrap();
    // Less than one refill second passes, so the balance stays empty.
    set_restricted(&env, 100);
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec(
        r#"
        assert(table.concat(Calls, ',') == 'first,secure', table.concat(Calls, ','))
        assert(#Errors == 1 and Errors[1][1] == 1)
        assert(Errors[1][2] == 'Script from "Second" has exceeded its execution time limit.', Errors[1][2])
    "#,
    )
    .unwrap();
    assert_eq!(restricted(&env), 0);
}

#[test]
fn the_localized_global_formats_the_refusal() {
    let env = entered_env();
    env.exec("ERROR_SCRIPT_EXECUTION_LIMIT = 'Limit: %s' Script('probe', 0, 'Probe')")
        .unwrap();
    set_restricted(&env, 0);
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec("assert(#Calls == 0 and Errors[1][2] == 'Limit: Probe')")
        .unwrap();
}

#[test]
fn a_disabled_throttle_stops_the_debit_but_not_the_admission_test() {
    let env = entered_env();
    env.exec("SetCVar('luaScriptBucketThrottleEnabled', '0') Script('probe', 400, 'Probe')")
        .unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    assert_eq!(restricted(&env), 1_000);
    set_restricted(&env, 0);
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec("assert(#Calls == 1 and #Errors == 1)").unwrap();
}

#[test]
fn a_zero_setting_is_ignored_and_a_lower_maximum_clamps() {
    let env = entered_env();
    env.exec("Script('secure', 0, nil)").unwrap();
    env.exec("SetCVar('luaScriptBucketThrottleMaxMsBurstRestricted', '0')")
        .unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    assert_eq!(restricted(&env), 1_000);
    env.exec("SetCVar('luaScriptBucketThrottleMaxMsBurstRestricted', '100')")
        .unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    assert_eq!(restricted(&env), 100);
}

#[test]
fn a_timer_callback_is_charged_and_refused() {
    let env = entered_env();
    env.exec(
        r#"
        function Timer()
            local callback = function() Calls[#Calls + 1] = 'timer' AdvanceScriptClock(200) end
            debug.setobjecttaint(callback, 'Probe')
            C_Timer.After(0, callback)
        end
        Timer()
    "#,
    )
    .unwrap();
    set_restricted(&env, 100);
    env.process_timers().unwrap();
    assert_eq!(restricted(&env), 0);
    env.exec("Timer()").unwrap();
    env.process_timers().unwrap();
    env.exec("assert(#Calls == 1 and #Errors == 1)").unwrap();
}

#[test]
fn a_reload_fills_the_balances() {
    let mut env = entered_env();
    set_restricted(&env, 0);
    env.exec("ReloadUI()").unwrap();
    assert!(env.service_headless_reload(&mut None).unwrap());
    assert_eq!(restricted(&env), 1_000);
}
