//! Wrath keeps Lua defaults for these functions.
#![cfg(not(feature = "client-wrath"))]

use std::time::Duration;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn callstack_height_tracks_nested_lua_calls() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    let (shallow, nested): (i64, i64) = env
        .eval(
            r#"
            local shallow = GetCallstackHeight()
            local function nested_call() return GetCallstackHeight() end
            return shallow, nested_call()
            "#,
        )
        .expect("nested stack heights should be readable");
    assert!(nested > shallow, "nested={nested}, shallow={shallow}");
}

/// The table of clean-room answer 30.
#[test]
fn callstack_height_counts_lua_and_native_callers_from_one() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local function one() local height = GetCallstackHeight(); return height end
        local function two() local height = one(); return height end
        local function check(label, want, got)
            assert(got == want, label .. ": want " .. want .. ", got " .. tostring(got))
        end
        local direct = GetCallstackHeight()
        check("chunk", 1, direct)
        check("one Lua function", 2, (one()))
        check("two Lua functions", 3, (two()))
        check("pcall of the native function", 2, (select(2, pcall(GetCallstackHeight))))
        check("pcall of a Lua function", 3, (select(2, pcall(one))))
        "#,
    )
    .expect("heights should match the client");
}

/// Clean-room answer 30: a script call adds no frame of its own.
#[test]
fn a_script_runs_directly_above_its_caller() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local shown
        local frame = CreateFrame("Frame", nil, UIParent)
        frame:Hide()
        frame:SetScript("OnShow", function() shown = GetCallstackHeight() end)
        frame:SetScript("OnEvent", function() EventHeight = GetCallstackHeight() end)
        frame:RegisterEvent("PLAYER_LOGIN")
        frame:Show()
        assert(shown == 3, "OnShow: want 3, got " .. tostring(shown))
        "#,
    )
    .expect("OnShow height should match the client");
    env.fire_event("PLAYER_LOGIN").expect("event should fire");
    env.exec("assert(EventHeight == 1, 'OnEvent: want 1, got ' .. tostring(EventHeight))")
        .expect("OnEvent height should match the client");
}

/// Clean-room answer 408, part 3; the heights count from the caller of the protected call.
#[test]
fn protected_calls_put_one_frame_between_caller_and_function() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local caller = GetCallstackHeight()
        local function height() local result = GetCallstackHeight(); return result end
        local function check(label, want, got)
            assert(got == caller + want, label .. ": want +" .. want .. ", got " .. tostring(got))
        end
        check("xpcall", 2, (select(2, xpcall(height, print))))
        check("securecallfunction", 2, (securecallfunction(height)))
        check("securecall", 2, (securecall(height)))
        local function runtime_error() local missing = nil; missing() end
        local function thrown_error() error("thrown") end
        check("handler after a runtime error", 3, (select(2, xpcall(runtime_error, height))))
        check("handler after error()", 4, (select(2, xpcall(thrown_error, height))))
        "#,
    )
    .expect("heights should match the client");
}

const RECORD_HEIGHTS: &str = r#"
    Calls = 0
    seterrorhandler(function()
        Calls = Calls + 1
        ErrorHeight, HandlerHeight = GetErrorCallstackHeight(), GetCallstackHeight()
    end)
    function RuntimeError() Height = GetCallstackHeight(); local missing = nil; missing() end
    function ThrownError() Height = GetCallstackHeight(); error("thrown") end
    function CheckHeights(label, height, above)
        assert(Calls == 1, label .. ": handler calls " .. Calls)
        assert(Height == height, label .. ": failing function at " .. tostring(Height))
        assert(ErrorHeight == height, label .. ": error height " .. tostring(ErrorHeight))
        assert(HandlerHeight == height + above, label .. ": handler at " .. HandlerHeight)
        assert(GetErrorCallstackHeight() == nil, label .. ": the height is cleared")
        Calls = 0
    end
"#;

fn env_with_recorded_heights() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(RECORD_HEIGHTS).expect("error handler");
    env
}

/// Clean-room answer 408, part 1. The timer row is INFERRED there.
#[test]
fn the_error_height_is_the_height_of_the_failing_function() {
    let env = env_with_recorded_heights();
    env.exec(
        r#"
        securecallfunction(RuntimeError)
        CheckHeights("runtime error", 3, 2)
        securecallfunction(ThrownError)
        CheckHeights("error()", 3, 3)
        securecallfunction(function() local result = ThrownError(); return result end)
        CheckHeights("nested function", 4, 3)

        local frame = CreateFrame("Frame", "HeightFrame", UIParent)
        frame:Hide()
        frame:SetScript("OnShow", RuntimeError)
        frame:Show()
        CheckHeights("OnShow", 3, 2)
        frame:SetScript("OnEvent", ThrownError)
        frame:RegisterEvent("PLAYER_LOGIN")
        "#,
    )
    .expect("heights in the same stack");
    env.fire_event("PLAYER_LOGIN").expect("event should fire");
    env.exec(r#"CheckHeights("OnEvent", 1, 3); C_Timer.After(0, RuntimeError)"#)
        .expect("heights in an event");
    std::thread::sleep(Duration::from_millis(5));
    env.process_timers().expect("timer should run");
    env.exec(r#"CheckHeights("timer", 1, 2)"#)
        .expect("heights in a timer callback");
}

#[test]
fn a_main_chunk_has_no_error_height() {
    env_with_recorded_heights()
        .exec(
            r#"
            local failing_chunk = loadstring("error('chunk')")
            securecallfunction(failing_chunk)
            assert(Calls == 1 and ErrorHeight == 0, tostring(ErrorHeight))
            local function caller() Height = GetCallstackHeight(); securecallfunction(failing_chunk) end
            caller()
            assert(Calls == 2 and ErrorHeight == Height, tostring(ErrorHeight))
            "#,
        )
        .expect("main chunks are skipped");
}

#[test]
fn a_height_set_by_lua_code_is_neither_replaced_nor_cleared() {
    env_with_recorded_heights()
        .exec(
            r#"
            SetErrorCallstackHeight(7)
            securecallfunction(ThrownError)
            assert(ErrorHeight == 7 and GetErrorCallstackHeight() == 7)
            SetErrorCallstackHeight(nil)
            securecallfunction(ThrownError)
            assert(ErrorHeight == 3 and GetErrorCallstackHeight() == nil)
            "#,
        )
        .expect("the stored height wins");
}

#[test]
fn the_error_height_is_unset_in_an_xpcall_handler_and_kept_inside_the_global_handler() {
    env_with_recorded_heights()
        .exec(
            r#"
            local ok, height = xpcall(ThrownError, GetErrorCallstackHeight)
            assert(ok == false and height == nil and Calls == 0)

            local calls, nested, after = 0
            seterrorhandler(function()
                calls = calls + 1
                nested = select(2, xpcall(ThrownError, GetErrorCallstackHeight))
                after = GetErrorCallstackHeight()
                error("the handler fails")
            end)
            securecallfunction(ThrownError)
            assert(calls == 1, "a failing handler is not called again")
            assert(nested == 3 and after == 3, tostring(nested) .. " " .. tostring(after))
            assert(GetErrorCallstackHeight() == nil, "cleared after a failing handler")
            "#,
        )
        .expect("nested errors");
}
