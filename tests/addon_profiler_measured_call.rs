//! `C_AddOnProfiler.MeasureCall` and its events, on every client that has the profiler.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_measured_call_gives_its_results_and_then_the_measurement() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local function work(first, second, third)
            C_AddOnProfiler.AddMeasuredCallEvent("start")
            local kept = {}
            for index = 1, 1000 do kept[index] = { index } end
            C_AddOnProfiler.AddMeasuredCallEvent("end")
            Kept = kept
            return third, second, first
        end
        local a, b, c, measured = C_AddOnProfiler.MeasureCall(work, 1, nil, 3)
        assert(a == 3 and b == nil and c == 1)
        assert(measured.elapsedMilliseconds > 0)
        assert(math.abs(measured.elapsedTicks / C_AddOnProfiler.GetTicksPerSecond() * 1000
            - measured.elapsedMilliseconds) < 0.001)
        assert(#measured.events == 2)
        assert(measured.events[1].name == "start" and measured.events[2].name == "end")
        assert(measured.events[2].elapsedTicks >= measured.events[1].elapsedTicks)
        C_AddOnProfiler.AddMeasuredCallEvent("outside")
        assert(#measured.events == 2)
    "#,
    );
}

#[test]
fn an_error_in_a_measured_call_goes_to_the_caller() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local ok, message = pcall(C_AddOnProfiler.MeasureCall, function() error("broken", 0) end)
        assert(not ok and message == "broken", message)
        local measured = C_AddOnProfiler.MeasureCall(function() end)
        assert(#measured.events == 0)
    "#,
    );
}
